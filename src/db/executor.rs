use crate::db::{
    query::QueryPlan,
    storage_engine::{self, StorageEngine},
};

pub struct ExecutorEngine {
    storage_engine: StorageEngine,
}

impl ExecutorEngine {
    pub fn new(storage_engine: StorageEngine) -> Self {
        ExecutorEngine { storage_engine }
    }

    pub fn execute(&self, query_plan: QueryPlan) {}
}
