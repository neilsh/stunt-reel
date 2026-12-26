use crate::LoadError;
use crate::assets::OpenAssets;
use std::collections::HashMap;

/// Each prop id's `(tris, placed)`, `placed` its `near` placements in the open-model folder's
/// `shapes.csv` ([`crate::island_features::parse_shapes`]) plus its [`far_placements`]; rows
/// with no `tris` skipped, none without the file.
pub(crate) fn shape_budgets(
    assets: &OpenAssets<'_>,
) -> Result<HashMap<u16, (u32, u32)>, LoadError> {
    let key = assets.open_key("shapes.csv");
    let Some(text) = assets.text(&key)? else {
        return Ok(HashMap::new());
    };
    let rows =
        crate::island_features::parse_shapes(&text).map_err(|e| LoadError::at(key.clone(), e))?;
    let far = far_placements(assets)?;
    Ok(rows
        .into_iter()
        .filter_map(|r| {
            let placed = r.near.saturating_add(far.get(&r.id).copied().unwrap_or(0));
            r.tris.map(|tris| (r.id, (tris, placed)))
        })
        .collect())
}

/// Each far version's island placements, from `far-shapes.csv`; empty when there is no file.
///
/// # Errors
/// An unreadable file, or a row whose `far` or `placed` is not a number.
pub fn far_placements(assets: &OpenAssets<'_>) -> Result<HashMap<u16, u32>, LoadError> {
    let key = assets.open_key("far-shapes.csv");
    let Some(text) = assets.text(&key)? else {
        return Ok(HashMap::new());
    };
    text.lines()
        .enumerate()
        .skip(1)
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(n, line)| {
            let at = || format!("{key}: row {}", n + 1);
            let mut fields = line.trim().split(',');
            let id = fields.next().unwrap_or_default().trim_start_matches("0x");
            let id = u16::from_str_radix(id, 16).map_err(|e| LoadError::at(at(), e))?;
            let placed = fields.next_back().unwrap_or_default();
            Ok((id, placed.parse().map_err(|e| LoadError::at(at(), e))?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::prop_assets::tests::{TREE_ROW, applied, car, mem_source};

    /// A far version with no `near` placement is budgeted by its own placements.
    #[test]
    fn a_far_row_is_budgeted_by_its_own_placements() {
        let table = format!("[pack]\nkeep_orientation = true\n\n{TREE_ROW}");
        let shapes = "id,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,tris,near\n\
            0x0001,0,0,0,4,9,3,,,6,0\n";
        let built = |far: &str| {
            let files = [
                ("open/packs/stunt-gen.toml", table.as_str()),
                ("open/shapes.csv", shapes),
                ("open/far-shapes.csv", far),
            ];
            let source = mem_source(&files, &[]);
            let mut tree = car(1, None);
            tree.max = [4.0, 9.0, 3.0];
            applied(&source, "stunt-gen", vec![tree]).map(|after| {
                after[0]
                    .mesh
                    .as_ref()
                    .expect("a recipe mesh")
                    .triangles
                    .len()
            })
        };
        let header = "far,relation,finer,placed\n";
        let few = built(&format!("{header}0x0001,one,0x0002,1\n")).expect("applies");
        let many = built(&format!("{header}0x0001,one,0x0002,2000\n")).expect("applies");
        assert!(few > 60, "placed once, it spends the floor of 200: {few}");
        // budget(6, 2000): 60 tris, the share floor.
        assert!(many <= 60, "placed 2,000 times: {many}");
        let err = built(&format!("{header}0x0001,one,0x0002,x\n")).expect_err("not a count");
        assert!(err.to_string().contains("far-shapes.csv: row 2"), "{err}");
    }
}
