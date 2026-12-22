//! # Capítulo 14 — Testing
//!
//! 📓 De tus notas: `basics/src/main.rs` (`#[should_panic(expected = ...)]`
//! y un doc test) y `mi_app/utilidades/src/lib.rs` (`it_works`).
//! Los tests de esos archivos viven ahora en `src/porcentaje.rs`,
//! `src/calculadora.rs` y `utilidades/src/lib.rs`.
//!
//! Aquí: un mini-módulo de "inventario" con una batería de tests que muestra
//! todas las herramientas habituales.
//!
//! Ejecutar los tests de este ejemplo:   cargo test --example 14_testing
//! Ver también la salida de println!:   cargo test --example 14_testing -- --nocapture
//! Incluir los tests #[ignore]:          cargo test --example 14_testing -- --include-ignored
//! Teoría:                               capitulos/14-testing.md

#[derive(Debug, PartialEq)]
pub enum ErrorStock {
    SinExistencias { pedido: u32, disponible: u32 },
    ProductoDesconocido(String),
}

#[derive(Default)]
pub struct Inventario {
    items: Vec<(String, u32)>,
}

impl Inventario {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reponer(&mut self, nombre: &str, cantidad: u32) {
        match self.items.iter_mut().find(|(n, _)| n == nombre) {
            Some((_, stock)) => *stock += cantidad,
            None => self.items.push((nombre.to_string(), cantidad)),
        }
    }

    pub fn stock(&self, nombre: &str) -> Option<u32> {
        self.items
            .iter()
            .find(|(n, _)| n == nombre)
            .map(|(_, s)| *s)
    }

    pub fn vender(&mut self, nombre: &str, cantidad: u32) -> Result<u32, ErrorStock> {
        let (_, stock) = self
            .items
            .iter_mut()
            .find(|(n, _)| n == nombre)
            .ok_or_else(|| ErrorStock::ProductoDesconocido(nombre.to_string()))?;
        if cantidad > *stock {
            return Err(ErrorStock::SinExistencias {
                pedido: cantidad,
                disponible: *stock,
            });
        }
        *stock -= cantidad;
        Ok(*stock)
    }

    /// Precondición: `cantidad > 0`. Violarla es un error de programación → panic.
    pub fn reservar(&mut self, nombre: &str, cantidad: u32) {
        assert!(cantidad > 0, "la reserva debe ser mayor que cero");
        let _ = self.vender(nombre, cantidad);
    }
}

fn main() {
    let mut inv = Inventario::new();
    inv.reponer("tornillo", 10);
    println!("vender 4 → {:?}", inv.vender("tornillo", 4));
    println!("vender 99 → {:?}", inv.vender("tornillo", 99));
    println!("\nEste ejemplo es sobre todo para TESTS:");
    println!("  cargo test --example 14_testing");
}

// `#[cfg(test)]`: este módulo SOLO se compila al ejecutar `cargo test`.
#[cfg(test)]
mod tests {
    use super::*; // trae todo lo del módulo padre, incluidos elementos privados

    /// Función auxiliar ("fixture") reutilizable entre tests.
    fn inventario_de_prueba() -> Inventario {
        let mut inv = Inventario::new();
        inv.reponer("tuerca", 5);
        inv
    }

    // ── Aserciones básicas ──

    #[test]
    fn reponer_suma_al_existente() {
        let mut inv = inventario_de_prueba();
        inv.reponer("tuerca", 3);
        assert_eq!(inv.stock("tuerca"), Some(8));
    }

    #[test]
    fn producto_inexistente_no_tiene_stock() {
        let inv = inventario_de_prueba();
        assert_eq!(inv.stock("clavo"), None);
        assert_ne!(inv.stock("tuerca"), None);
    }

    #[test]
    fn vender_con_mensaje_personalizado() {
        let mut inv = inventario_de_prueba();
        let quedan = inv.vender("tuerca", 2).unwrap();
        // Mensaje extra (formato de println!) que se muestra si falla:
        assert!(quedan == 3, "esperaba 3 tuercas, quedan {quedan}");
    }

    // ── Comprobar errores ──

    #[test]
    fn vender_de_mas_devuelve_error() {
        let mut inv = inventario_de_prueba();
        assert_eq!(
            inv.vender("tuerca", 9),
            Err(ErrorStock::SinExistencias {
                pedido: 9,
                disponible: 5
            })
        );
    }

    #[test]
    fn vender_desconocido() {
        let mut inv = inventario_de_prueba();
        // matches! sirve cuando no te importan todos los datos de la variante
        assert!(matches!(
            inv.vender("clavo", 1),
            Err(ErrorStock::ProductoDesconocido(_))
        ));
    }

    // ── Pánicos esperados ──

    #[test]
    #[should_panic(expected = "mayor que cero")]
    fn reservar_cero_entra_en_panico() {
        inventario_de_prueba().reservar("tuerca", 0);
    }

    // ── Tests que devuelven Result: permiten usar `?` ──

    #[test]
    fn flujo_completo() -> Result<(), ErrorStock> {
        let mut inv = inventario_de_prueba();
        inv.vender("tuerca", 1)?;
        inv.vender("tuerca", 1)?;
        assert_eq!(inv.stock("tuerca"), Some(3));
        Ok(())
    }

    // ── Tests lentos o especiales ──

    #[test]
    #[ignore = "lento: ejecútalo con -- --include-ignored"]
    fn muchas_operaciones() {
        let mut inv = Inventario::new();
        for i in 0..100_000 {
            inv.reponer("x", i % 3);
        }
        assert!(inv.stock("x").unwrap() > 0);
    }
}
