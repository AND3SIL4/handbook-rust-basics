//! Submódulo `tienda::avisos`.
//!
//! 📓 De tus notas: `mi_app/src/tienda/another.rs` (renombrado para que el
//! nombre diga qué hace).

/// Función pública: accesible como `manual_rust::tienda::avisos::bienvenida()`.
pub fn bienvenida() {
    println!("¡Bienvenido a la tienda! {}", firma());
}

/// Función privada: solo visible dentro de este módulo (y sus hijos).
fn firma() -> &'static str {
    "— Ferris 🦀"
}
