//! The three numbers of the statistics.

use serde::Serialize;
use utoipa::ToSchema;
use utoipa::openapi::{KnownFormat, Object, ObjectBuilder, SchemaFormat, Type};

use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::statistics::figures_value_object::FiguresValueObject;

/// The whole of a share.
const MOST_PERCENT: f64 = 100.0;

/// How the API describes an accuracy; `utoipa` takes no named number in its attributes.
pub(crate) fn accuracy() -> Object {
    percent("Percent of the right ones.")
}

/// How the API describes a consistency.
pub(crate) fn consistency() -> Object {
    percent("Percent, 100 for an even speed; left out for a spot with fewer than 2 measured times.")
}

/// How the API describes a share.
pub(crate) fn percent(description: &str) -> Object {
    ObjectBuilder::new()
        .schema_type(Type::Number)
        .format(Some(SchemaFormat::KnownFormat(KnownFormat::Double)))
        .description(Some(description))
        .minimum(Some(0.0))
        .maximum(Some(MOST_PERCENT))
        .build()
}

/// A record with the three numbers after its own fields.
macro_rules! record_with_figures {
    ($(#[$about:meta])* $name:ident { $($own:tt)* }) => {
        $(#[$about])*
        #[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
        #[serde(deny_unknown_fields)]
        pub(crate) struct $name {
            $($own)*
            /// Words per minute; left out for a spot without a measured time.
            #[serde(skip_serializing_if = "Option::is_none")]
            #[schema(minimum = 0, nullable = false)]
            pub(crate) speed: Option<f64>,
            /// Percent of the right ones.
            #[schema(schema_with = accuracy)]
            pub(crate) accuracy: f64,
            /// Percent, 100 for an even speed; left out for a spot with fewer than 2 measured
            /// times.
            #[serde(skip_serializing_if = "Option::is_none")]
            #[schema(schema_with = consistency)]
            pub(crate) consistency: Option<f64>,
        }
    };
}
pub(crate) use record_with_figures;

record_with_figures! {
    /// How something was typed, as in the results of a test.
    FiguresResponse {}
}

impl From<FiguresValueObject> for FiguresResponse {
    fn from(figures: FiguresValueObject) -> Self {
        Self {
            speed: figures.speed.map(from_thousandths),
            accuracy: from_thousandths(figures.accuracy),
            consistency: figures.consistency.map(from_thousandths),
        }
    }
}

#[cfg(test)]
#[path = "figures_response_test.rs"]
mod figures_response_test;
