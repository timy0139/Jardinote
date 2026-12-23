///retourne une erreur si dimension invalide
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErreurDimension {
    NonPositive,
}

///planche de culture
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Planche {
    longueur_mm: u64,
    largeur_mm: u64,
}

///crée une planche à partir des dimensions fournis
impl Planche {
    pub fn nouvelle(longueur_mm: i64, largeur_mm: i64) -> Result<Self, ErreurDimension> {
        if longueur_mm <= 0 || largeur_mm <= 0 {
            return Err(ErreurDimension::NonPositive);
        }

        Ok(Self {
            longueur_mm: longueur_mm as u64,
            largeur_mm: largeur_mm as u64,
        })
    }

    pub fn longueur_mm(&self) -> u64 {
        self.longueur_mm
    }

    pub fn largeur_mm(&self) -> u64 {
        self.largeur_mm
    }

    pub fn surface_mm2(&self) -> u128 {
        u128::from(self.longueur_mm) * u128::from(self.largeur_mm)
    }

    pub fn surface_m2(&self) -> f64 {
        self.surface_mm2() as f64 / 1_000_000.0
    }
}
