#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbRole {
    Empleado,
    Ventas,
    Rrhh,
    Contaduria,
    Gerente,
    Ceo,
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
        }
    }
    pub fn resolve_role(rol: &str, area_tipo: Option<&str>) -> Option<DbRole> {
        match (rol, area_tipo) {
            ("CEO", _) => Some(DbRole::Ceo),
            ("GERENTE", _) => Some(DbRole::Gerente),
            ("EMPLEADO" | "SUPERVISOR", Some("VENTAS")) => Some(DbRole::Ventas),
            ("EMPLEADO" | "SUPERVISOR", Some("RRHH")) => Some(DbRole::Rrhh),
            ("EMPLEADO" | "SUPERVISOR", Some("CONTADURIA")) => Some(DbRole::Contaduria),
            ("EMPLEADO" | "SUPERVISOR", _) => Some(DbRole::Empleado),
            _ => None, // CLIENTE, ADMIN: decide qué rol de BD les corresponde
        }
    }
}
