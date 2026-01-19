use async_trait::async_trait;
use diesel_async::scoped_futures::ScopedFutureExt;
use diesel_async::AsyncConnection;
use diesel_async::AsyncPgConnection;

use super::database::DbPool;
use super::repositories::task_repository::{TaskRepository, TaskRepositoryImpl};

#[async_trait]
pub trait UnitOfWork {
    type TaskRepo: TaskRepository;

    fn task_repository(&mut self) -> &mut Self::TaskRepo;
    async fn commit(self) -> Result<(), String>;
    async fn rollback(self) -> Result<(), String>;
}

pub struct UnitOfWorkImpl<'a> {
    conn: &'a mut AsyncPgConnection,
    task_repo: TaskRepositoryImpl<'a>,
    committed: bool,
}

impl<'a> UnitOfWorkImpl<'a> {
    pub fn new(conn: &'a mut AsyncPgConnection) -> Self {
        let task_repo = TaskRepositoryImpl::new(conn);
        Self {
            conn,
            task_repo,
            committed: false,
        }
    }
}

#[async_trait]
impl<'a> UnitOfWork for UnitOfWorkImpl<'a> {
    type TaskRepo = TaskRepositoryImpl<'a>;

    fn task_repository(&mut self) -> &mut Self::TaskRepo {
        &mut self.task_repo
    }

    async fn commit(mut self) -> Result<(), String> {
        self.committed = true;
        Ok(())
    }

    async fn rollback(mut self) -> Result<(), String> {
        self.committed = false;
        Ok(())
    }
}

pub async fn with_transaction<F, T>(pool: &DbPool, f: F) -> Result<T, String>
where
    F: for<'a> FnOnce(&'a mut UnitOfWorkImpl<'a>) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, String>> + Send + 'a>> + Send,
    T: Send,
{
    let mut conn = pool
        .get()
        .await
        .map_err(|e| format!("Failed to get connection from pool: {}", e))?;

    conn.transaction::<T, String, _>(|conn| {
        async move {
            let mut uow = UnitOfWorkImpl::new(conn);
            let result = f(&mut uow).await?;
            uow.commit().await?;
            Ok(result)
        }
        .scope_boxed()
    })
    .await
}
