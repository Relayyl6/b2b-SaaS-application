use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CartsCollaborateRequest {
    pub dealer_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CartsCollaborateResponse {
    pub target: i32,
    pub achieved: i32,
    pub progress_percent: i32,
}

