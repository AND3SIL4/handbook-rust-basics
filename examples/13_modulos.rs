//! # Capítulo 13 — Módulos, crates y workspaces
//!
//! 📓 De tus notas: `mi_app/` → módulo `tienda` con `carrito` y `another`,
//! y el crate de librería `utilidades`.
//!
//! Este ejemplo USA código de otros sitios:
//!   • `manual_rust::tienda`  → src/tienda.rs + src/tienda/*.rs  (crate de librería de este paquete)
//!   • `utilidades`           → utilidades/src/lib.rs            (otro crate del workspace)
//!   • un módulo en línea definido aquí mismo
//!
//! Ejecutar:  cargo run --example 13_modulos
//! Teoría:    capitulos/13-modulos-crates-workspaces.md

// `use` trae nombres al ámbito actual para no escribir la ruta completa.
use manual_rust::tienda::{self, Carrito}; // `self` importa también el módulo `tienda`
use utilidades::titulo;

/// Módulo en línea. En proyectos reales suele ir en su propio archivo.
mod banco {
    // Todo es PRIVADO por defecto. `pub` lo abre al módulo padre.
    pub struct Cuenta {
        pub titular: String, // campo público
        saldo: u32,          // campo privado: solo se cambia con métodos
    }

    impl Cuenta {
        pub fn new(titular: &str) -> Self {
            Cuenta {
                titular: titular.to_string(),
                saldo: 0,
            }
        }

        pub fn depositar(&mut self, cantidad: u32) {
            self.saldo += cantidad;
            auditoria::registrar("depósito", cantidad);
        }

        pub fn saldo(&self) -> u32 {
            self.saldo
        }
    }

    // Submódulo privado: solo `banco` puede usarlo.
    mod auditoria {
        pub fn registrar(operacion: &str, cantidad: u32) {
            println!("  [auditoría] {operacion}: {cantidad}");
        }
    }

    pub mod utilidades_banco {
        /// `super::` sube un nivel (al módulo `banco`).
        pub fn cuenta_demo() -> super::Cuenta {
            let mut c = super::Cuenta::new("demo");
            c.depositar(100);
            c
        }
    }
}

fn main() {
    println!("=== 1. Módulo de la librería (tienda) ===");
    tienda::avisos::bienvenida();
    let mut carrito = Carrito::new();
    carrito
        .agregar("pan", 1.20)
        .agregar("café", 4.50)
        .agregar("leche", 0.99);
    println!("productos: {:?}", carrito.nombres());
    println!(
        "total: {:.2} ({} artículos)",
        carrito.total(),
        carrito.cantidad()
    );
    // carrito.productos  // ❌ E0616: campo privado

    println!("\n=== 2. Otro crate del workspace (utilidades) ===");
    println!("utilidades::add(2, 3) = {}", utilidades::add(2, 3));
    println!("titulo(\"fERRIS\") = {}", titulo("fERRIS"));

    println!("\n=== 3. Módulo en línea y visibilidad ===");
    let mut cuenta = banco::Cuenta::new("Ana");
    cuenta.depositar(50);
    println!("{} tiene {}", cuenta.titular, cuenta.saldo());
    // cuenta.saldo = 1_000_000;           // ❌ campo privado
    // banco::auditoria::registrar("x", 1) // ❌ módulo privado
    let demo = banco::utilidades_banco::cuenta_demo();
    println!("demo tiene {}", demo.saldo());
}
