use tokio_cron_scheduler::{Job, JobScheduler, JobSchedulerError};
use tracing::{info};
pub struct GlobalScheduler {
    scheduler: JobScheduler,
}

impl GlobalScheduler {
    pub async fn new() -> Result<Self, JobSchedulerError> {
        let scheduler = JobScheduler::new().await?;
        Ok(Self { scheduler })
    }

    pub async fn add_job<F>(&self, cron_expr: &str, task_name: &str, task: F) -> Result<(), JobSchedulerError>
    where
        F: Fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'static>> + Send + Sync + 'static + Clone,
    {
        let task_name = task_name.to_string();
        
        let job = Job::new_async(cron_expr, move |_uuid, _l| {
            let task_name_clone = task_name.clone();
            let task_clone = task.clone();
            Box::pin(async move {
                info!("Executing scheduled job: {}", task_name_clone);
                task_clone().await;
                info!("Completed scheduled job: {}", task_name_clone);
            })
        })?;

        self.scheduler.add(job).await?;
        Ok(())
    }

    pub async fn start(&self) -> Result<(), JobSchedulerError> {
        info!("Starting global cron scheduler...");
        self.scheduler.start().await?;
        Ok(())
    }
}
