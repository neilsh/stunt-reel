//! Fitted open models as bytes, for the web player's worker to hand to the page.
//!
//! The page takes them from the worker (ADR 0068) or from the copy its last visit kept (ADR 0078).
//! Both ends are the same build, which the copy's address names, so the bytes carry no version.

use serde::{Deserialize, Serialize};
use stunt_core::island_palette::IslandPalette;
use stunt_core::sprite::SpriteImage;
use stunt_core::world::{IslandFeatures, OpenHill, PropOpenModel};

use crate::island_features::{OpenModels, ShapeRow};
use crate::provenance::Origin;

/// [`OpenModels`] as it is written, its cels sorted by image id so equal models give equal bytes.
#[derive(Serialize)]
struct WireRef<'a> {
    features: &'a IslandFeatures,
    props: &'a [PropOpenModel],
    shapes: &'a [ShapeRow],
    hills: &'a [OpenHill],
    cels: Vec<(u16, &'a SpriteImage)>,
    palette: Option<&'a IslandPalette>,
    origins: &'a [(u16, Origin)],
}

/// [`WireRef`] as it is read back; the fields must stay in step with it.
#[derive(Deserialize)]
struct Wire {
    features: IslandFeatures,
    props: Vec<PropOpenModel>,
    shapes: Vec<ShapeRow>,
    hills: Vec<OpenHill>,
    cels: Vec<(u16, SpriteImage)>,
    palette: Option<IslandPalette>,
    origins: Vec<(u16, Origin)>,
}

/// `models` as `postcard` bytes for [`decode_open_models`].
///
/// # Errors
/// [`postcard::Error`] if a value cannot be encoded.
pub fn encode_open_models(models: &OpenModels) -> Result<Vec<u8>, postcard::Error> {
    let mut cels: Vec<(u16, &SpriteImage)> =
        models.cels.iter().map(|(&id, cel)| (id, cel)).collect();
    cels.sort_unstable_by_key(|&(id, _)| id);
    let wire = WireRef {
        features: &models.features,
        props: &models.props,
        shapes: &models.shapes,
        hills: &models.hills,
        cels,
        palette: models.palette.as_ref(),
        origins: &models.origins,
    };
    postcard::to_allocvec(&wire)
}

/// The models [`encode_open_models`] wrote.
///
/// # Errors
/// [`postcard::Error`] when `bytes` are not open models from the same build.
pub fn decode_open_models(bytes: &[u8]) -> Result<OpenModels, postcard::Error> {
    let wire: Wire = postcard::from_bytes(bytes)?;
    Ok(OpenModels {
        features: wire.features,
        props: wire.props,
        shapes: wire.shapes,
        hills: wire.hills,
        cels: wire.cels.into_iter().collect(),
        palette: wire.palette,
        origins: wire.origins,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{default_dir, read_open_models};
    use stunt_core::contracts::EmissiveMaterial;
    use stunt_core::world::MeshJoint;

    /// The committed open models decode equal to the fitted ones, and encode the same twice.
    #[test]
    fn committed_open_models_decode_equal_to_the_fit() {
        let fitted = read_open_models(&default_dir()).expect("committed open models");
        assert!(
            fitted
                .props
                .iter()
                .any(|p| p.id == 0x7F02 && p.mesh.as_ref().is_some_and(|m| !m.triangles.is_empty()))
                && !fitted.cels.is_empty(),
            "a plane recipe mesh and the cels ride the handoff"
        );
        assert!(
            fitted
                .props
                .iter()
                .any(|p| p.mesh.as_ref().is_some_and(|m| m.keep_orientation)),
            "a kept-orientation mesh rides the handoff"
        );
        assert!(!fitted.origins.is_empty(), "origins ride the handoff");
        assert!(
            fitted
                .shapes
                .iter()
                .any(|r| r.films_create.is_some_and(|n| n > 0)),
            "a film count rides the handoff"
        );
        let bytes = encode_open_models(&fitted).expect("encodes");
        assert!(
            bytes == encode_open_models(&fitted).expect("encodes"),
            "encoding is not repeatable"
        );
        let decoded = decode_open_models(&bytes).expect("decodes");
        assert!(
            decoded == fitted,
            "decoded models differ from the fitted ones"
        );
    }

    #[test]
    fn other_bytes_are_an_error() {
        decode_open_models(&[0xff; 4]).unwrap_err();
    }

    /// Exact placement, joints, decals and materials survive a same-build Postcard round trip.
    #[test]
    fn exact_bounds_joints_and_materials_roundtrip_through_the_handoff() {
        let mut models = read_open_models(&default_dir()).expect("committed open models");
        let mesh = models
            .props
            .iter_mut()
            .filter_map(|p| p.mesh.as_mut())
            .find(|m| !m.triangles.is_empty() && m.materials.is_empty())
            .expect("a prop mesh with no materials");
        mesh.exact_bounds = true;
        mesh.joints = vec![MeshJoint {
            triangles: 0..1,
            pivot: [1.0, 2.0, 3.0],
            axis: [0.0, 1.0, 0.0],
            operand: 0x14,
        }];
        assert!(mesh.set_material(0, EmissiveMaterial::night([10, 20, 200])));
        mesh.decals = 1;
        mesh.under_decals = vec![0];
        let bytes = encode_open_models(&models).expect("encodes");
        let decoded = decode_open_models(&bytes).expect("decodes");
        assert_eq!(decoded, models);
        let carried = decoded
            .props
            .iter()
            .filter_map(|p| p.mesh.as_ref())
            .find(|m| m.joints.iter().any(|j| j.operand == 0x14))
            .expect("the jointed mesh survives");
        assert!(carried.exact_bounds, "exact_bounds survives");
        assert_eq!(carried.joints.len(), 1);
        assert_eq!(
            (carried.decals, carried.under_decals.as_slice()),
            (1, [0].as_slice())
        );
        assert_eq!(carried.material_slot(0), 8);
        assert_eq!(
            carried.materials.slots().nth(8),
            Some(&EmissiveMaterial::night([10, 20, 200]))
        );
    }
}
