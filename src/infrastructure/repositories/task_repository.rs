use async_trait::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use diesel_async::AsyncPgConnection;

use crate::domain::models::task::Task;
use crate::schema::tasks;

#[derive(Queryable, Insertable, AsChangeset, Selectable)]
#[diesel(table_name = tasks)]
pub struct TaskEntity {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub assignee: Option<String>,
    pub creator: String,
    pub tags: Vec<Option<String>>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<TaskEntity> for Task {
    fn from(entity: TaskEntity) -> Self {
        Task {
            id: entity.id,
            title: entity.title,
            description: entity.description,
            status: entity.status,
            priority: entity.priority,
            assignee: entity.assignee,
            creator: entity.creator,
            tags: entity.tags.into_iter().filter_map(|t| t).collect(),
            created_at: entity.created_at,
            updated_at: entity.updated_at,
        }
    }
}

impl From<Task> for TaskEntity {
    fn from(task: Task) -> Self {
        TaskEntity {
            id: task.id,
            title: task.title,
            description: task.description,
            status: task.status,
            priority: task.priority,
            assignee: task.assignee,
            creator: task.creator,
            tags: task.tags.into_iter().map(Some).collect(),
            created_at: task.created_at,
            updated_at: task.updated_at,
        }
    }
}

#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn find_by_id(&self, id: &str) -> Result<Option<Task>, String>;
    async fn find_all(&self) -> Result<Vec<Task>, String>;
    async fn find_by_status(&self, status: &str) -> Result<Vec<Task>, String>;
    async fn find_by_assignee(&self, assignee: &str) -> Result<Vec<Task>, String>;
    async fn create(&self, task: Task) -> Result<Task, String>;
    async fn update(&self, task: Task) -> Result<Task, String>;
    async fn delete(&self, id: &str) -> Result<(), String>;
}

pub struct TaskRepositoryImpl<'a> {
    conn: &'a mut AsyncPgConnection,
}

impl<'a> TaskRepositoryImpl<'a> {
    pub fn new(conn: &'a mut AsyncPgConnection) -> Self {
        Self { conn }
    }
}

#[async_trait]
impl<'a> TaskRepository for TaskRepositoryImpl<'a> {
    async fn find_by_id(&self, id: &str) -> Result<Option<Task>, String> {
        tasks::table
            .find(id)
            .select(TaskEntity::as_select())
            .first::<TaskEntity>(self.conn)
            .await
            .map(|entity| Some(entity.into()))
            .or_else(|e| match e {
                diesel::result::Error::NotFound => Ok(None),
                _ => Err(format!("Error finding task: {}", e)),
            })
    }

    async fn find_all(&self) -> Result<Vec<Task>, String> {
        tasks::table
            .select(TaskEntity::as_select())
            .load::<TaskEntity>(self.conn)
            .await
            .map(|entities| entities.into_iter().map(|e| e.into()).collect())
            .map_err(|e| format!("Error loading tasks: {}", e))
    }

    async fn find_by_status(&self, status: &str) -> Result<Vec<Task>, String> {
        tasks::table
            .filter(tasks::status.eq(status))
            .select(TaskEntity::as_select())
            .load::<TaskEntity>(self.conn)
            .await
            .map(|entities| entities.into_iter().map(|e| e.into()).collect())
            .map_err(|e| format!("Error loading tasks by status: {}", e))
    }

    async fn find_by_assignee(&self, assignee: &str) -> Result<Vec<Task>, String> {
        tasks::table
            .filter(tasks::assignee.eq(assignee))
            .select(TaskEntity::as_select())
            .load::<TaskEntity>(self.conn)
            .await
            .map(|entities| entities.into_iter().map(|e| e.into()).collect())
            .map_err(|e| format!("Error loading tasks by assignee: {}", e))
    }

    async fn create(&self, task: Task) -> Result<Task, String> {
        let entity: TaskEntity = task.into();
        diesel::insert_into(tasks::table)
            .values(&entity)
            .returning(TaskEntity::as_returning())
            .get_result::<TaskEntity>(self.conn)
            .await
            .map(|e| e.into())
            .map_err(|e| format!("Error creating task: {}", e))
    }

    async fn update(&self, task: Task) -> Result<Task, String> {
        let entity: TaskEntity = task.into();
        diesel::update(tasks::table.find(&entity.id))
            .set(&entity)
            .returning(TaskEntity::as_returning())
            .get_result::<TaskEntity>(self.conn)
            .await
            .map(|e| e.into())
            .map_err(|e| format!("Error updating task: {}", e))
    }

    async fn delete(&self, id: &str) -> Result<(), String> {
        diesel::delete(tasks::table.find(id))
            .execute(self.conn)
            .await
            .map(|_| ())
            .map_err(|e| format!("Error deleting task: {}", e))
    }
}
