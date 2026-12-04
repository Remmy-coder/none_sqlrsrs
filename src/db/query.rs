#[derive(Debug, PartialEq, Eq, Clone, Hash)]
pub struct Identifier(String);

impl From<String> for Identifier {
    fn from(value: String) -> Self {
        Identifier(value)
    }
}

#[derive(Debug)]
pub struct QueryPlan {
    projection: Vec<Identifier>,
    table: Identifier,
}

pub struct QueryPlanner {}

impl QueryPlanner {
    pub fn new() -> Self {
        QueryPlanner {}
    }

    pub fn plan(&self) {}
}
