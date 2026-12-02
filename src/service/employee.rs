use axum::{Json, extract::Path, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    ApiError, crud,
    handlers::session::Session,
    model::{
        db_role::DbRole,
        usuario::{Empleado, EmpleadoPost},
    },
    utils::hash::hash_password,
};

impl crud::Get for Empleado {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(&[
            DbRole::Rrhh,
            DbRole::Gerente,
            DbRole::Supervisor,
            DbRole::Ceo,
        ])?;
        let employees: Vec<Empleado> =
            sqlx::query_as( "SELECT id, rol, nombre, correo, telefono, salario, estado, area, sucursal FROM v_usuario_detalle")
                .fetch_all(&mut *s.tx)
                .await?;

        Ok(Json(employees))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        let employee: Option<Empleado> =
            sqlx::query_as("SELECT id, rol, nombre, correo, telefono, salario, estado, area, sucursal FROM v_usuario_detalle WHERE id=$1")
            .bind(id)
                .fetch_optional(&mut *s.tx)
                .await?;

        match employee {
            None => Err(ApiError::NotFound),
            Some(e) => Ok(Json(e)),
        }
    }
}

impl crud::Post for Empleado {
    async fn post_one(
        mut s: Session,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(&[
            DbRole::Rrhh,
            DbRole::Gerente,
            DbRole::Supervisor,
            DbRole::Ceo,
        ])?;
        let pw_hash = hash_password(&payload.contrasenna)?;
        tracing::info!("Hash generado");
        let created: Uuid = sqlx::query_scalar(
            "INSERT INTO usuario
                (id_rol, nombre, correo, telefono, contrasena, salario, id_sucursal, id_area, supervisor, estado)
            VALUES
                ((SELECT id FROM rol WHERE nombre=$1), $2, $3, $4, $5, $6, $7, $8, $9, $10)
            RETURNING id"
            )
            .bind(payload.rol.to_string())
            .bind(payload.nombre)
            .bind(payload.correo)
            .bind(payload.telefono)
            .bind(pw_hash)
            .bind(payload.salario)
            .bind(payload.sucursal)
            .bind(payload.area)
            .bind(payload.supervisor)
            .bind(payload.estado.unwrap_or_default().to_string())
            .fetch_one(&mut *s.tx)
            .await?;

        let res: Self::Output = sqlx::query_as(
            "SELECT id, rol, nombre, correo, telefono, salario, estado, area, sucursal
            FROM v_usuario_detalle WHERE id=$1",
        )
        .bind(created)
        .fetch_one(&mut *s.tx)
        .await?;

        Ok(Json(res))
    }

    type Input = EmpleadoPost;

    type Output = Self;
}

impl crud::Update for Empleado {
    type Input = EmpleadoPost;
    type Output = Self;
    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(&[
            DbRole::Rrhh,
            DbRole::Gerente,
            DbRole::Supervisor,
            DbRole::Ceo,
        ])?;
        tracing::info!("Hash generado");
        let updated: Uuid = sqlx::query_scalar(
            "UPDATE usuario
                SET id_rol=(SELECT id FROM rol WHERE nombre=$1), nombre=$2, correo=$3,
                telefono=$4, salario=$5, id_sucursal=$6, id_area=$7,
                supervisor=$8, estado=$9
            WHERE id=$11
            RETURNING id",
        )
        .bind(payload.rol.to_string())
        .bind(payload.nombre)
        .bind(payload.correo)
        .bind(payload.telefono)
        .bind(payload.salario)
        .bind(payload.sucursal)
        .bind(payload.area)
        .bind(payload.supervisor)
        .bind(payload.estado.unwrap_or_default().to_string())
        .bind(id)
        .fetch_one(&mut *s.tx)
        .await?;

        let res: Self::Output = sqlx::query_as(
            "SELECT id, rol, nombre, correo, telefono, salario, estado, area, sucursal
            FROM v_usuario_detalle WHERE id=$1",
        )
        .bind(updated)
        .fetch_one(&mut *s.tx)
        .await?;

        Ok(Json(res))
    }
}

impl crud::Delete for Empleado {
    async fn delete_one(
        mut s: Session,
        Path(id): Path<Uuid>,
    ) -> Result<axum::http::StatusCode, ApiError> {
        s.require(&[
            DbRole::Rrhh,
            DbRole::Gerente,
            DbRole::Supervisor,
            DbRole::Ceo,
        ])?;
        let res = sqlx::query("DELETE FROM usuario WHERE id=$1")
            .bind(id)
            .execute(&mut *s.tx)
            .await?;

        if res.rows_affected() == 0 {
            Err(ApiError::NotFound)
        } else {
            Ok(StatusCode::NO_CONTENT)
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PwChange {
    old: String,
    new: String,
}

// Necesita el JWT, al igual que todo :(
pub fn update_password(
    mut s: Session,
    Path(id): Path<Uuid>,
    Json(payload): Json<PwChange>,
) -> Result<StatusCode, ApiError> {
    Err(ApiError::WrongCredentials)
}
