use laravel::db::{Direction, Order, col};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Enum, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

/// Query string shared by every server-paginated data table. The page number
/// itself is read by `paginate` from `?page=`.
#[laravel::query]
#[derive(Serialize)]
pub struct TableQuery {
    #[validate(max_length(100))]
    pub search: Option<String>,
    #[validate(max_length(50))]
    pub sort: Option<String>,
    #[default]
    pub direction: SortDirection,
    #[default = 10]
    #[validate(min_value(1), max_value(100))]
    pub per_page: u64,
}

impl TableQuery {
    /// Orders by the requested column only when it is in `sortable`, so the
    /// client can never inject an arbitrary column name.
    pub fn order(&self, sortable: &[&'static str]) -> Option<Order> {
        let column = sortable.iter().find(|column| self.sort.as_deref() == Some(**column))?;
        let direction = match self.direction {
            SortDirection::Asc => Direction::Asc,
            SortDirection::Desc => Direction::Desc,
        };

        Some(col(*column).order(direction))
    }
}
