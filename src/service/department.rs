use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{
        area::{Area, AreaPost, AreaPut, Department},
        db_role::DbRole,
        errors::ApiError,
    },
    traits::crud,
};

// ---- GET /sucursales/{id}/areas : áreas con supervisor y nº de empleados ----
impl crud::Filter for Department {
    async fn filter_many(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[DbRole::Supervisor, DbRole::Gerente, DbRole::Ceo])?;
        let res: Vec<Self> = sqlx::query_as(
            "SELECT id, nombre, supervisor, empleados
             FROM v_area WHERE id_sucursal = $1 ORDER BY nombre",
        )
        .bind(id)
        .fetch_all(&mut *s.tx)
        .await?;
        Ok(Json(res))
    }
}

// ---- CRUD de áreas (la relación área -> sucursal vive aquí) ----
impl crud::Get for Area {
    // Lectura abierta a cualquier sesión: el RLS limita a las áreas de su sucursal
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        let rows: Vec<Self> =
            sqlx::query_as("SELECT id, id_sucursal, nombre, tipo FROM area ORDER BY nombre")
                .fetch_all(&mut *s.tx)
                .await?;
        Ok(Json(rows))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        let row: Option<Self> =
            sqlx::query_as("SELECT id, id_sucursal, nombre, tipo FROM area WHERE id = $1")
                .bind(id)
                .fetch_optional(&mut *s.tx)
                .await?;
        row.map(Json).ok_or(ApiError::NotFound)
    }
}

impl crud::Post for Area {
    type Input = AreaPost;
    type Output = Self;

    async fn post_one(
        mut s: Session,
        Json(p): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(&[DbRole::Ceo])?;

        let nombre = p.nombre.trim().to_owned();
        if nombre.is_empty() || nombre.chars().count() > 64 {
            return Err(ApiError::BadRequest);
        }

        // La sucursal debe existir: es lo que relaciona el área con su sucursal
        let existe: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM sucursal WHERE id = $1)")
                .bind(p.id_sucursal)
                .fetch_one(&mut *s.tx)
                .await?;
        if !existe {
            return Err(ApiError::NotFound);
        }

        let res: Self = sqlx::query_as(
            "INSERT INTO area (id_sucursal, nombre, tipo) VALUES ($1, $2, $3)
             RETURNING id, id_sucursal, nombre, tipo",
        )
        .bind(p.id_sucursal)
        .bind(nombre)
        .bind(p.tipo.unwrap_or_default().to_string())
        .fetch_one(&mut *s.tx)
        .await?;

        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Update for Area {
    type Input = AreaPut;
    type Output = Self;

    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(p): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(&[DbRole::Ceo])?;

        let nombre = p.nombre.trim().to_owned();
        if nombre.is_empty() || nombre.chars().count() > 64 {
            return Err(ApiError::BadRequest);
        }

        let res: Option<Self> = sqlx::query_as(
            "UPDATE area SET nombre = $1, tipo = COALESCE($2, tipo) WHERE id = $3
             RETURNING id, id_sucursal, nombre, tipo",
        )
        .bind(nombre)
        .bind(p.tipo.map(|t| t.to_string()))
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?;

        let res = res.ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Delete for Area {
    /// Si el área aún tiene empleados o movimientos, las FK hacen fallar el DELETE (409).
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(&[DbRole::Ceo])?;
        let res = sqlx::query("DELETE FROM area WHERE id = $1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?;

        if res.rows_affected() == 0 {
            return Err(ApiError::NotFound);
        }
        s.commit().await?;
        Ok(StatusCode::NO_CONTENT)
    }
}
