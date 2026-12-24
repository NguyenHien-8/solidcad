//! solidcore's validity checks ([`BodyChecks`]): the calls of this crate's validity module,
//! unchanged.

<<<<<<< HEAD
use solidcraft_kernel_api::validation::{BodyChecks, Validity};
=======
use solidcraft_kernel_api::validation::{BodyChecks, Crossing, Validity};
>>>>>>> nguyenhien

use super::Solidcore;
use crate::body::Body;

impl BodyChecks for Solidcore {
    fn validity(&self, body: &Body) -> Validity {
        crate::validity::validity(body)
    }

    fn largest_gap(&self, body: &Body) -> Result<Option<f64>, String> {
        crate::validity::largest_gap(body)
    }
<<<<<<< HEAD
=======

    fn crossing(&self, body: &Body) -> Result<Option<Crossing>, String> {
        crate::validity::crossing(body)
    }
>>>>>>> nguyenhien
}
