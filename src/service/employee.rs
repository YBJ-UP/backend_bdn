use axum::{Json, extract::Path, http::StatusCode};
use uuid::Uuid;

use crate::{
    handlers::session::Session,
    model::{
        db_role::DbRole,
        errors::ApiError,
        usuario::{Empleado, EmpleadoPatch, EmpleadoPost},
    },
    traits::crud,
    utils::hash::{hash_password, verify_password},
};

const LECTURA: &[DbRole] = &[DbRole::Rrhh, DbRole::Ceo];
const ESCRITURA: &[DbRole] = &[DbRole::Rrhh, DbRole::Ceo];

// Esto y por_id la neta los hizo claude, no pensaba hacerlo así pero me da más flojera revertirlo
// Total no es como que no lo entienda
macro_rules! empleado_sql {
    ($tail:literal) => {
        concat!(
            "SELECT id, rol, nombre, correo, telefono, salario, estado, area, sucursal \
             FROM v_usuario_detalle ",
            $tail
        )
    };
}

async fn por_id(s: &mut Session, id: Uuid) -> Result<Option<Empleado>, ApiError> {
    Ok(sqlx::query_as(empleado_sql!("WHERE id = $1"))
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?)
}

impl crud::Get for Empleado {
    async fn get_many(mut s: Session) -> Result<Json<Vec<Self>>, ApiError> {
        s.require(LECTURA)?;
        let rows: Vec<Empleado> = sqlx::query_as(empleado_sql!("ORDER BY nombre"))
            .fetch_all(&mut *s.tx)
            .await?;
        Ok(Json(rows))
    }

    async fn get_one(mut s: Session, Path(id): Path<Uuid>) -> Result<Json<Self>, ApiError> {
        s.require(LECTURA)?;
        por_id(&mut s, id)
            .await?
            .map(Json)
            .ok_or(ApiError::NotFound)
    }
}

impl crud::Post for Empleado {
    type Input = EmpleadoPost;
    type Output = Self;

    async fn post_one(
        mut s: Session,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(ESCRITURA)?;

        if payload.contrasenna.chars().count() < 8 {
            return Err(ApiError::BadRequest);
        }
        let pw = payload.contrasenna.clone();
        let pw_hash = tokio::task::spawn_blocking(move || hash_password(&pw))
            .await
            .map_err(|_| ApiError::CreatedToken)??;

        let created: Uuid = sqlx::query_scalar(
            "INSERT INTO usuario
                (id_rol, nombre, correo, telefono, contrasena, salario,
                 id_sucursal, id_area, supervisor, estado)
             VALUES
                ((SELECT id FROM rol WHERE nombre = $1), $2, $3, $4, $5, $6, $7, $8, $9, $10)
             RETURNING id",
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

        let res = por_id(&mut s, created).await?.ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Update for Empleado {
    type Input = EmpleadoPatch;
    type Output = Self;

    async fn update_one(
        mut s: Session,
        Path(id): Path<Uuid>,
        Json(payload): Json<Self::Input>,
    ) -> Result<Json<Self::Output>, ApiError> {
        s.require(ESCRITURA)?;

        // No al final no creo que este lleve autenticación así, por que si el ceo lo quiere editar
        // no necesitaría la contraseña
        //
        // // NO ENTIENDO POR QUE QUIERE UNA TUPLA UNARIA AHHH
        // let stored_hash: Option<(Option<String>,)> =
        //     sqlx::query_as("SELECT contrasena FROM usuario WHERE correo = $1")
        //         .bind(&payload.correo)
        //         .fetch_optional(&mut *s.tx)
        //         .await?;
        //
        // if let Some((Some(stored),)) = stored_hash {
        //     if !verify_password(&payload.contrasenna, &stored) {
        //         return Err(ApiError::WrongCredentials);
        //     }
        // } else {
        //     // Supongo que puede dar Some(None) si es un cliente pero el cliente no tiene acceso a
        //     // la base así que equis
        //     return Err(ApiError::NotFound);
        // }

        let updated: Option<Uuid> = sqlx::query_scalar(
            "UPDATE usuario SET
                id_rol      = (SELECT id FROM rol WHERE nombre = $1),
                nombre      = $2,
                correo      = $3,
                telefono    = $4,
                salario     = $5,
                id_sucursal = COALESCE($6, id_sucursal),
                id_area     = COALESCE($7, id_area),
                supervisor  = $8,
                estado      = COALESCE($9, estado)
             WHERE id = $10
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
        .bind(payload.estado.map(|e| e.to_string()))
        .bind(id)
        .fetch_optional(&mut *s.tx)
        .await?;

        let updated = updated.ok_or(ApiError::NotFound)?;
        let res = por_id(&mut s, updated).await?.ok_or(ApiError::NotFound)?;
        s.commit().await?;
        Ok(Json(res))
    }
}

impl crud::Delete for Empleado {
    async fn delete_one(mut s: Session, Path(id): Path<Uuid>) -> Result<StatusCode, ApiError> {
        s.require(ESCRITURA)?;
        let res = sqlx::query("DELETE FROM usuario WHERE id = $1")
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
