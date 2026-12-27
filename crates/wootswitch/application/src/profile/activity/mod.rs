use domain_driven_design_core::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ProfileActivity {
    Activity,
    Inactivity,
}

impl Layer for ProfileActivity {
    type Layer = ApplicationLayer;
}
