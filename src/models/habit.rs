#[derive(Debug, Clone)]
pub struct Habit {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub is_active: bool,
}