use axum::{Json, extract::Path};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{area::Department, db_role::DbRole, errors::ApiError},
    traits::crud,
};

impl crud::Filter for Department {
    async fn filter_many(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Supervisor, DbRole::Gerente, DbRole::Ceo])?;
        let res: Vec<Self> = sqlx::query_as(
            "SELECT id, nombre, supervisor, empleados FROM v_area_empleado WHERE sucursal = $1",
        )
        .bind(id)
        .fetch_all(&mut *s.tx)
        .await?;

        Ok(Json(res))
    }
}
