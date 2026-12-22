//! Módulo `tienda`.
//!
//! 📓 De tus notas: `mi_app/src/tienda.rs`. Este archivo declara los submódulos;
//! Rust busca su código en la carpeta `src/tienda/`.
//!
//! `pub mod` hace que el submódulo sea visible fuera de `tienda`.
//! `pub use` *reexporta* un elemento para acortar la ruta a quien lo use:
//! en lugar de `manual_rust::tienda::carrito::Carrito` se puede escribir
//! `manual_rust::tienda::Carrito`.

pub mod avisos;
pub mod carrito;

pub use carrito::Carrito;
