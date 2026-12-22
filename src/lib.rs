//! # manual_rust
//!
//! Crate de librería del manual. Contiene el código que se *reutiliza* desde los
//! ejemplos y que sirve para practicar **módulos** (capítulo 13) y **tests**
//! (capítulo 14), incluidos los *doc tests* que ves abajo.
//!
//! - `cargo test`            → ejecuta tests unitarios + doc tests de la librería
//! - `cargo doc --open`      → genera y abre la documentación HTML de este crate
//!
//! Estructura de módulos (estilo moderno, sin `mod.rs`):
//!
//! ```text
//! src/
//! ├── lib.rs          ← raíz del crate (este archivo)
//! ├── calculadora.rs  ← mod calculadora
//! ├── porcentaje.rs   ← mod porcentaje
//! ├── tienda.rs       ← mod tienda  (declara sus submódulos)
//! └── tienda/
//!     ├── avisos.rs   ← mod tienda::avisos
//!     └── carrito.rs  ← mod tienda::carrito
//! ```

pub mod calculadora;
pub mod porcentaje;
pub mod tienda;
