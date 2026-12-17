use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ListTasks {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
