//! How each recipe row's model sits in its prop's box, as built and at [`FitMode::Exact`]
//! (#3538).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use stunt_core::world::{OpenModelMesh, PropOpenModel};
use stunt_gen::FitMode;
use stunt_gen::fit::{SizeFault, face_bounds, size_faults};

use super::{PackFile, RecipeRow, recipe_site, shape_budgets};
use crate::LoadError;
use crate::assets::OpenAssets;

/// A corner moving more than this share of the box's longest side shows.
const VISIBLE_MOVE: f32 = 0.01;
/// The widest range of shares along one axis that one drafted table may hold.
const WIDEST_TABLE: f32 = 0.15;

/// One `stunt-gen` recipe row measured against its prop's box.
#[derive(Clone, Debug)]
pub struct RowSize {
    /// The prop id.
    pub id: u16,
    /// The recipe's name.
    pub recipe: String,
    /// The row's `kind` parameter, or a tree's `species`.
    pub kind: Option<String>,
    /// Whether the recipe already builds the row at [`FitMode::Exact`].
    pub exact: bool,
    /// Whether the row is held to the flat tile rule, which no table excuses.
    pub flat: bool,
    /// The `off_size` table the row names.
    pub excuse: Option<String>,
    /// The box the row is built in: width, height and length in metres.
    pub size: [f32; 3],
    /// The exact model's side over the box's along x, y and z; 0 along a side of no size.
    pub shares: [f32; 3],
    /// How the exact model misses the box under the row's rule.
    pub faults: Vec<SizeFault>,
    /// The faults left once the exact model is centred and stood on the floor.
    pub seated: Vec<SizeFault>,
    /// The longest way a corner lies between the model as built today and the exact one, in
    /// metres.
    pub moved: f32,
}

impl RowSize {
    /// Whether centring and grounding clears a floor, middle or reach fault.
    #[must_use]
    pub fn seats(&self) -> bool {
        let seatable = |fault: &SizeFault| match *fault {
            SizeFault::Floor(_) => Some((0, 1)),
            SizeFault::Centre { axis, .. } => Some((1, axis)),
            SizeFault::Reach { axis, .. } => Some((2, axis)),
            _ => None,
        };
        self.faults
            .iter()
            .filter_map(seatable)
            .any(|fault| !self.seated.iter().filter_map(seatable).any(|s| s == fault))
    }

    /// [`Self::moved`] as a share of the box's longest side.
    #[must_use]
    pub fn moved_share(&self) -> f32 {
        let longest = self.size.into_iter().fold(0.0, f32::max);
        if longest > 0.0 {
            self.moved / longest
        } else {
            0.0
        }
    }

    /// Whether the exact model has a fault, or differs visibly from today's.
    #[must_use]
    pub fn needs_look(&self) -> bool {
        !self.faults.is_empty() || self.moved_share() > VISIBLE_MOVE
    }
}

/// Every `[[recipe]]` row of the `stunt-gen` pack, built as its recipe builds it and at
/// [`FitMode::Exact`], in the pack's order.
///
/// # Errors
/// Unreadable open models, no `stunt-gen` pack, a row with no prop or no triangle budget, or a
/// row that does not build.
pub fn row_sizes(assets: &OpenAssets<'_>) -> Result<Vec<RowSize>, LoadError> {
    let pack: PackFile = crate::packs::read_pack(assets, "stunt-gen")?
        .ok_or_else(|| LoadError::message("there is no stunt-gen pack"))?;
    let props: HashMap<u16, PropOpenModel> = crate::island_features::load_props(assets)?
        .into_iter()
        .map(|p| (p.id, p))
        .collect();
    let budgets = shape_budgets(assets)?;
    pack.recipe
        .iter()
        .map(|row| {
            let missing = |what: &str| {
                LoadError::message(format!("recipe row {:#06X} has no {what}", row.id))
            };
            let prop = props.get(&row.id).ok_or_else(|| missing("prop"))?;
            let &(tris, placed) = budgets
                .get(&row.id)
                .ok_or_else(|| missing("triangle budget"))?;
            row_size(row, prop, stunt_gen::budget(tris, placed))
                .map_err(|e| LoadError::at(pack.row_key("stunt-gen", row), e))
        })
        .collect()
}

fn row_size(row: &RecipeRow, prop: &PropOpenModel, budget: u32) -> Result<RowSize, LoadError> {
    let site = recipe_site(row, prop, budget)?;
    let build = |fit| {
        stunt_gen::recipe::build_row_as(
            &row.recipe,
            toml::Value::Table(row.params.clone()),
            &site,
            fit,
        )
        .map_err(|e| LoadError::at(format!("recipe row {:#06X}", row.id), e))
    };
    let today = build(None)?;
    let mut exact = build(Some(FitMode::Exact))?;
    let moved = longest_move(&today, &exact).ok_or_else(|| {
        LoadError::message(format!("recipe row {:#06X}: two builds differ", row.id))
    })?;
    let rule = row.size_rule(prop);
    let (lo, hi) = face_bounds(&exact);
    let mut shares = [0.0; 3];
    for ((share, side), (lo, hi)) in shares.iter_mut().zip(site.size).zip(lo.into_iter().zip(hi)) {
        if side > 0.0 {
            *share = (hi - lo) / side;
        }
    }
    let faults = size_faults(&exact, site.size, &rule);
    seat(&mut exact);
    let kind = if row.recipe == "tree" {
        "species"
    } else {
        "kind"
    };
    Ok(RowSize {
        id: row.id,
        recipe: row.recipe.clone(),
        kind: row
            .params
            .get(kind)
            .and_then(toml::Value::as_str)
            .map(str::to_owned),
        exact: today.exact_bounds,
        flat: rule.flat,
        excuse: row.off_size.clone(),
        size: site.size,
        shares,
        faults,
        seated: size_faults(&exact, site.size, &rule),
        moved,
    })
}

/// The longest distance between matching corners of two builds of one row, decals left out;
/// `None` when their triangles do not match one to one.
fn longest_move(a: &OpenModelMesh, b: &OpenModelMesh) -> Option<f32> {
    if a.triangles.len() != b.triangles.len() || a.decals != b.decals {
        return None;
    }
    let faces = a.triangles.len().saturating_sub(a.decals);
    let corners = |m: &OpenModelMesh| -> Vec<[f32; 3]> {
        m.triangles
            .iter()
            .take(faces)
            .flat_map(|(t, _)| *t)
            .collect()
    };
    Some(
        corners(a)
            .into_iter()
            .zip(corners(b))
            .map(|(p, q)| {
                let squares = p.into_iter().zip(q).map(|(p, q)| (p - q) * (p - q));
                squares.sum::<f32>().sqrt()
            })
            .fold(0.0, f32::max),
    )
}

/// Centres `mesh`'s faces in `x` and `z` and stands them on `y = 0`, as [`size_faults`]
/// measures them.
fn seat(mesh: &mut OpenModelMesh) {
    let (lo, hi) = face_bounds(mesh);
    if mesh.triangles.len() <= mesh.decals {
        return;
    }
    let by = [lo[0].midpoint(hi[0]), lo[1], lo[2].midpoint(hi[2])];
    for (corners, _) in &mut mesh.triangles {
        for corner in corners {
            for (v, by) in corner.iter_mut().zip(by) {
                *v -= by;
            }
        }
    }
}

/// The axes a row's model is too short or (`true`) too long along.
type Missed = Vec<(usize, bool)>;

/// A drafted table: its rows' ids and the least and greatest share along each axis.
#[derive(Default)]
struct Draft {
    ids: Vec<u16>,
    off: [Option<[f32; 2]>; 3],
}

impl Draft {
    /// Adds `row`, its ranges rounded outward to 0.01, and says whether it did: a table with
    /// rows takes no row that would make a range wider than [`WIDEST_TABLE`].
    fn add(&mut self, row: &RowSize, missed: &[(usize, bool)]) -> bool {
        let mut off = self.off;
        for &(axis, _) in missed {
            let (Some(&share), Some(range)) = (row.shares.get(axis), off.get_mut(axis)) else {
                return false;
            };
            // A table's least share must be above 0.
            let least = ((share * 100.0).floor() / 100.0).max(0.001);
            let most = (share * 100.0).ceil() / 100.0;
            let [lo, hi] = range.unwrap_or([least, most]);
            let (lo, hi) = (lo.min(least), hi.max(most));
            if !self.ids.is_empty() && hi - lo > WIDEST_TABLE + 1e-4 {
                return false;
            }
            *range = Some([lo, hi]);
        }
        self.off = off;
        self.ids.push(row.id);
        true
    }
}

/// Drafts the `[off_size.<name>]` tables the `wanted` rows of `rows` need.
///
/// Covers rows whose exact models are still the wrong size once seated, grouped by kind and by
/// the sides they miss, each table with a blank reason for the author to write.
/// Table names skip those `rows` already use in the same recipe. Rows that already name a
/// table, and faults no table excuses, are listed in comments.
#[must_use]
pub fn draft_off_sizes(rows: &[RowSize], wanted: impl Fn(&RowSize) -> bool) -> String {
    let mut groups: BTreeMap<(&str, &str, Missed), Vec<&RowSize>> = BTreeMap::new();
    let mut notes = String::new();
    for row in rows.iter().filter(|row| wanted(row)) {
        if row.seated.is_empty() {
            continue;
        }
        let id = row.id;
        let words = || {
            let faults: Vec<String> = row.seated.iter().map(ToString::to_string).collect();
            faults.join(", ")
        };
        if let Some(name) = &row.excuse {
            let _ = writeln!(
                notes,
                "# {} {id:#06X} is past its off_size.{name}: {}",
                row.recipe,
                words()
            );
            continue;
        }
        let mut missed = Missed::new();
        let excusable = !row.flat
            && row.seated.iter().all(|fault| match *fault {
                SizeFault::Size { axis, share } => {
                    missed.push((axis, share > 1.0));
                    true
                }
                // A reach fault goes with its side's size fault.
                SizeFault::Reach { .. } => true,
                _ => false,
            });
        if excusable && !missed.is_empty() {
            let kind = row.kind.as_deref().unwrap_or(&row.recipe);
            groups
                .entry((&row.recipe, kind, missed))
                .or_default()
                .push(row);
        } else {
            let _ = writeln!(
                notes,
                "# {} {id:#06X}: no table excuses this, seat or fix it: {}",
                row.recipe,
                words()
            );
        }
    }

    let mut used: BTreeSet<(&str, String)> = rows
        .iter()
        .filter_map(|r| Some((r.recipe.as_str(), r.excuse.clone()?)))
        .collect();
    let mut out = String::new();
    for ((recipe, kind, missed), mut members) in groups {
        members.sort_by(|a, b| {
            missed
                .iter()
                .map(|&(axis, _)| {
                    let share = |row: &RowSize| row.shares.get(axis).copied().unwrap_or(0.0);
                    share(a).total_cmp(&share(b))
                })
                .fold(std::cmp::Ordering::Equal, std::cmp::Ordering::then)
                .then(a.id.cmp(&b.id))
        });
        let mut drafts = vec![Draft::default()];
        for row in members {
            if !drafts
                .last_mut()
                .is_some_and(|draft| draft.add(row, &missed))
            {
                let mut next = Draft::default();
                next.add(row, &missed);
                drafts.push(next);
            }
        }
        for draft in drafts {
            let mut name = kind.to_owned();
            let mut n = 1;
            while used.contains(&(recipe, name.clone())) {
                n += 1;
                name = format!("{kind}_{n}");
            }
            let ids: Vec<String> = draft.ids.iter().map(|id| format!("{id:#06X}")).collect();
            let _ = writeln!(
                out,
                "# {recipe} {}: off_size = \"{name}\"\n[off_size.{name}]\nreason = \"\"",
                ids.join(", ")
            );
            for (axis, range) in ["x", "y", "z"].into_iter().zip(draft.off) {
                if let Some([lo, hi]) = range {
                    let _ = writeln!(out, "{axis} = [{lo}, {hi}]");
                }
            }
            out.push('\n');
            used.insert((recipe, name));
        }
    }
    out.push_str(&notes);
    out
}

#[cfg(test)]
mod tests;
