use crate::listing::ProfileListing;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;
use std::marker::PhantomData;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ListingQuery<QueryErrorType> {
    query_error: PhantomData<QueryErrorType>,
}

impl<QueryErrorType> Layer for ListingQuery<QueryErrorType> {
    type Layer = ApplicationLayer;
}

impl<QueryErrorType> Query for ListingQuery<QueryErrorType> {
    type Output = Result<ProfileListing, QueryErrorType>;
}

impl<QueryErrorType> From<()> for ListingQuery<QueryErrorType> {
    fn from(_: ()) -> Self {
        let query_error = PhantomData;
        Self { query_error }
    }
}
