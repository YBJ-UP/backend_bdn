#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbRole {
    Empleado,
    Ventas,
    Rrhh,
    Contaduria, // Ventas pero interno
    Gerente,
    Ceo,
    Supervisor,
}

impl DbRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Empleado => "rol_empleado",
            Self::Ventas => "rol_ventas",
            Self::Rrhh => "rol_rrhh",
            Self::Contaduria => "rol_contaduria",
            Self::Gerente => "rol_gerente",
            Self::Ceo => "rol_ceo",
            Self::Supervisor => "rol_supervisor",
        }
    }
    pub fn resolve_role(rol: &str, area_tipo: Option<&str>) -> Option<DbRole> {
        match (rol, area_tipo) {
            ("CEO", _) => Some(DbRole::Ceo),
            ("GERENTE", _) => Some(DbRole::Gerente),
            ("SUPERVISOR", _) => Some(DbRole::Supervisor),
            ("EMPLEADO", Some("VENTAS")) => Some(DbRole::Ventas),
            ("EMPLEADO", Some("RRHH")) => Some(DbRole::Rrhh),
            ("EMPLEADO", Some("CONTADURIA")) => Some(DbRole::Contaduria),
            ("EMPLEADO", _) => Some(DbRole::Empleado),
            _ => None, // CLIENTE, ADMIN: decide qué rol de BD les corresponde
        }
    }
}
