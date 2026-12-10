use laravel::queue::{Queueable, job};

use crate::actions::provisioning;

#[derive(Queueable)]
pub struct ProvisionService {
    pub service_id: i64,
}

#[job(tries = 3)]
impl ProvisionService {
    async fn handle(self) -> laravel::Result<()> {
        provisioning::provision(self.service_id).await
    }
}

#[derive(Queueable)]
pub struct ServiceAction {
    pub service_id: i64,
    pub action: String,
    pub reason: Option<String>,
}

#[job(tries = 3)]
impl ServiceAction {
    async fn handle(self) -> laravel::Result<()> {
        provisioning::run_action(self.service_id, &self.action, self.reason.as_deref()).await
    }
}
