use jardinote_core::geometry::{ErreurDimension, Planche};

#[test]
fn cree_planche_valide_et_calcule_surface_exacte() {
    let planche = Planche::nouvelle(4_000, 1_200).expect("dimensions valides");

    assert_eq!(planche.longueur_mm(), 4_000);
    assert_eq!(planche.largeur_mm(), 1_200);
    assert_eq!(planche.surface_mm2(), 4_800_000);
    assert_eq!(planche.surface_m2(), 4.8);
}

#[test]
fn refuse_dimensions_nulles_ou_negatives() {
    assert_eq!(
        Planche::nouvelle(0, 1_200),
        Err(ErreurDimension::NonPositive)
    );
    assert_eq!(
        Planche::nouvelle(4_000, 0),
        Err(ErreurDimension::NonPositive)
    );
    assert_eq!(
        Planche::nouvelle(-100, 1_200),
        Err(ErreurDimension::NonPositive)
    );
    assert_eq!(
        Planche::nouvelle(4_000, -50),
        Err(ErreurDimension::NonPositive)
    );
}
