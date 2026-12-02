# Backend BDN

Repositorio para la API de un proyecto de Bases de Datos en la Nube.

La API gestiona el personal, las sucursales y áreas, los clientes, el catálogo de servicios y paquetes, las ventas con sus detalles y los movimientos internos (compras y ventas de cada área) de una empresa de servicios.

Esta API fue desarrollada en Rust 1.99.0 utilizando las siguientes tecnologías principales:

| Crate                    | Versión | Uso                                                     |
| ------------------------ | ------- | ------------------------------------------------------- |
| `axum`                   | 0.8.9   | Framework web y enrutamiento                            |
| `axum-extra`             | 0.12.6  | Extractores adicionales necesarios para la autorización |
| `argon2`                 | 0.6.0   | Hash y verificación de contraseñas                      |
| `jsonwebtoken`           | 11.1.0  | Generación y validación de JWT                          |
| `sqlx`                   | 0.9.0   | Acceso a PostgreSQL                                     |
| `tokio`                  | 1.54.1  | Runtime asíncrono                                       |
| `serde`                  | 1.0.229 | Serialización y deserialización                         |
| `serde_json`             | 1.0.154 | Manejo de JSON para serde                               |
| `bigdecimal`             | 0.4.11  | Equivalente a NUMERIC de postgres                       |
| `uuid`                   | 1.29.2  | Identificadores                                         |
| `time`                   | 0.3.55  | Fechas y horas                                          |
| `strum` / `strum_macros` | 0.28.0  | Conversión de enums a cadenas de manera sencilla        |
| `tracing`                | 0.1.44  | Registro de eventos                                     |
| `tracing-subscriber`     | 0.3.23  | Salida de los registros                                 |
| `dotenv`                 | 0.15.0  | Cargado de variables de entorno                         |

## Funcionamiento

La API hace uso de JWT para la autenticación de usuarios. La autorización se apoya en PostgreSQL:

1. El cliente inicia sesión en `/auth/login` y recibe un token `Bearer`.
2. En cada petición se abre una transacción, se asigna `app.user_id` con el usuario del token y se cambia al rol de base de datos que le corresponde.
3. Las acciones del usuario se ven limitadas por la implementación de Row Level Security en la base de datos.
   
## Base de datos

## Ejecución
Para ejecutar la API, hay que correr el siguiente comando:

```
cargo run
# o cargo run --release
```

Es necesario configurar primero el archivo `.env`, ya que la API no se ejecutará si las variables `DATABASE_URL` y `JWT_SECRET` no se configuran. Igualmente, se puede cambiar el puerto mediante la variable de entorno `PORT`, pero esto es opcional, y la API debe de poder establecer una conexión exitosa con la base de datos para poder ejecutarse.

## Autenticación

Todos los endpoints, salvo `/` y `/auth/login`, requieren la cabecera:

```
Authorization: Bearer <access_token>
```

## Endpoints

### General y autenticación

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/` | Verificación de estado |
| POST | `/auth/login` | Inicio de sesión. Recibe `email` y `password` y devuelve `access_token` y `token_type` |

### Empleados

| Método | Ruta                       | Descripción                                                     | Roles               |
| ------ | -------------------------- | --------------------------------------------------------------- | ------------------- |
| GET    | `/employees`               | Lista el personal con rol, área y sucursal                      | RRHH, CEO           |
| POST   | `/employees`               | Da de alta a un empleado                                        | RRHH, CEO           |
| GET    | `/employees/{id}`          | Consulta un empleado                                            | RRHH, CEO           |
| PATCH  | `/employees/{id}`          | Actualiza los datos de un empleado                              | RRHH, CEO           |
| DELETE | `/employees/{id}`          | Elimina un empleado                                             | RRHH, CEO           |
| PATCH  | `/employees/{id}/password` | Cambia la contraseña. Solo el propio usuario, con `old` y `new` | Usuario autenticado |

### Clientes
Los clientes solamente existen como registros. No se puede iniciar sesión como uno.

| Método | Ruta                  | Descripción                                                                 | Roles                |
| ------ | --------------------- | --------------------------------------------------------------------------- | -------------------- |
| GET    | `/clients`            | Lista los clientes                                                          | Ventas, CEO          |
| POST   | `/clients`            | Registra un cliente                                                         | Ventas, CEO          |
| GET    | `/clients/{id}`       | Consulta un cliente                                                         | Ventas, CEO          |
| PATCH  | `/clients/{id}`       | Actualiza un cliente                                                        | Ventas, CEO          |
| DELETE | `/clients/{id}`       | Elimina un cliente, causa conflicto si existe un registro que lo referencie | Ventas, CEO          |
| GET    | `/clients/{id}/sales` | Historial de ventas de un cliente                                           | Ventas, Gerente, CEO |

### Sucursales

| Método | Ruta                        | Descripción                                                   | Roles                    |
| ------ | --------------------------- | ------------------------------------------------------------- | ------------------------ |
| GET    | `/offices`                  | Lista las sucursales con su gerente y número de áreas         | Gerente, RRHH, CEO       |
| POST   | `/offices`                  | Crea una sucursal                                             | CEO                      |
| GET    | `/offices/{id}`             | Consulta una sucursal                                         | Gerente, RRHH, CEO       |
| PATCH  | `/offices/{id}`             | Actualiza una sucursal                                        | CEO                      |
| DELETE | `/offices/{id}`             | Elimina una sucursal vacía                                    | CEO                      |
| DELETE | `/offices/{id}/cascade`     | Elimina la sucursal y todas sus áreas en una sola transacción | CEO                      |
| GET    | `/offices/{id}/departments` | Áreas de una sucursal con su supervisor y número de empleados | Supervisor, Gerente, CEO |

### Áreas

| Método | Ruta                | Descripción                                                                           | Roles            |
| ------ | ------------------- | ------------------------------------------------------------------------------------- | ---------------- |
| GET    | `/departments`      | Lista las áreas visibles para el usuario                                              | Cualquier sesión |
| POST   | `/departments`      | Crea un área. Requiere `id_sucursal`                                                  | CEO              |
| GET    | `/departments/{id}` | Consulta un área                                                                      | Cualquier sesión |
| PATCH  | `/departments/{id}` | Actualiza el nombre o tipo del área                                                   | CEO              |
| DELETE | `/departments/{id}` | Elimina un área. Causa conflictos si hay empleados o movimientos registrados con esta | CEO              |

### Servicios y paquetes

| Método | Ruta                                | Descripción                                       |
| ------ | ----------------------------------- | ------------------------------------------------- |
| GET    | `/services`                         | Lista los servicios                               |
| POST   | `/services`                         | Crea un servicio                                  |
| GET    | `/services/{id}`                    | Consulta un servicio                              |
| PATCH  | `/services/{id}`                    | Actualiza un servicio                             |
| DELETE | `/services/{id}`                    | Elimina un servicio                               |
| GET    | `/packs`                            | Lista los paquetes con su número de servicios     |
| POST   | `/packs`                            | Crea un paquete                                   |
| PATCH  | `/packs/{id}`                       | Actualiza un paquete                              |
| DELETE | `/packs/{id}`                       | Elimina un paquete                                |
| GET    | `/packs/{id}/services`              | Servicios que contiene un paquete                 |
| POST   | `/packs/{id}/services`              | Agrega un servicio a un paquete con `id_servicio` |
| DELETE | `/packs/{id}/services/{service_id}` | Quita un servicio de un paquete                   |

### Ventas

| Método | Ruta                  | Descripción                                                                 | Roles                |
| ------ | --------------------- | --------------------------------------------------------------------------- | -------------------- |
| GET    | `/sales`              | Lista las ventas con cliente, sucursal y total                              | Ventas, Gerente, CEO |
| POST   | `/sales`              | Crea una venta junto con todos sus detalles en una transacción.             | Ventas, CEO          |
| GET    | `/sales/{id}`         | Consulta una venta                                                          | Ventas, Gerente, CEO |
| PATCH  | `/sales/{id}`         | Cambia el estado (`PENDIENTE`, `REALIZADO`, `CANCELADO`)                    | Ventas, Gerente, CEO |
| DELETE | `/sales/{id}`         | Elimina la venta y sus detalles. Una venta `REALIZADO` solo la borra el CEO | Ventas, Gerente, CEO |
| GET    | `/sales/{id}/details` | Renglones de una venta con concepto, cantidad, precio y subtotal            | Ventas, Gerente, CEO |

### Movimientos internos

| Método | Ruta                     | Descripción                     | Roles                    |
| ------ | ------------------------ | ------------------------------- | ------------------------ |
| GET    | `/movements`             | Lista los movimientos internos  | Contaduría, Gerente, CEO |
| POST   | `/movements`             | Registra un movimiento          | Contaduría, CEO          |
| GET    | `/movements/catalog`     | Catálogo de tipos de movimiento | Contaduría, Gerente, CEO |
| GET    | `/movements/office/{id}` | Movimientos de una sucursal     | Contaduría, Gerente, CEO |
| GET    | `/movements/{id}`        | Consulta un movimiento          | Contaduría, Gerente, CEO |
| PATCH  | `/movements/{id}`        | Actualiza costo y motivo        | Contaduría, CEO          |
| DELETE | `/movements/{id}`        | Elimina un movimiento           | Contaduría, CEO          |

## Códigos de error

| Código | Significado |
|---|---|
| 400 | Datos inválidos o violación de un `CHECK` |
| 401 / 403 | Token inválido, credenciales incorrectas o sin permiso |
| 404 | Recurso inexistente |
| 409 | Conflicto: dato duplicado o registro con dependencias |