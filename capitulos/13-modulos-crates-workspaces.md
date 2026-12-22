# 13 · Módulos, crates y workspaces

[Índice](../README.md) · ← [12 · Concurrencia](12-concurrencia.md) · Siguiente → [14 · Testing](14-testing.md)

> ▶️ `cargo run --example 13_modulos` · 📄 [`examples/13_modulos.rs`](../examples/13_modulos.rs)
> 📓 De tus notas: `mi_app/` (`tienda`, `carrito`, `another`, crate `utilidades`).
> **Este propio proyecto** es el ejemplo: mira `Cargo.toml`, `src/` y `utilidades/`.

## Vocabulario

| Término | Qué es | En este proyecto |
|---|---|---|
| **Paquete** | un `Cargo.toml` | `manual_rust`, `utilidades` |
| **Crate** | una unidad de compilación: binario o librería | `src/lib.rs`, cada `examples/*.rs` |
| **Módulo** | un espacio de nombres dentro de un crate | `tienda`, `tienda::carrito` |
| **Workspace** | varios paquetes que comparten `Cargo.lock` y `target/` | la raíz `manual-rust/` |

- Crate binario: `src/main.rs` (o `src/bin/*.rs`, `examples/*.rs`) → tiene `main`.
- Crate librería: `src/lib.rs` → se usa desde otros crates.
- Un paquete puede tener **una** librería y **varios** binarios.

## Módulos en archivos 📓

```text
src/
├── lib.rs           pub mod tienda;
├── tienda.rs        pub mod avisos; pub mod carrito; pub use carrito::Carrito;
└── tienda/
    ├── avisos.rs
    └── carrito.rs
```

`mod x;` le dice al compilador: "busca el módulo en `x.rs` o en `x/mod.rs`".
El estilo `tienda.rs` + carpeta `tienda/` (el que usabas en `mi_app`) es el
**moderno**; `tienda/mod.rs` es el antiguo, y sigue funcionando.

⚠️ Un archivo **no es un módulo** hasta que alguien lo declara con `mod`. Si
creas `src/tienda/nuevo.rs` y no añades `pub mod nuevo;` en `tienda.rs`, se
ignora.

## Visibilidad

Todo es **privado por defecto** (visible solo en su módulo y en sus hijos).

| Modificador | Visible en |
|---|---|
| (nada) | el módulo actual y sus hijos |
| `pub` | cualquier sitio que pueda ver al padre |
| `pub(crate)` | todo el crate, pero no fuera |
| `pub(super)` | el módulo padre |

En structs, la visibilidad es **por campo**:

```rust
pub struct Cuenta {
    pub titular: String,   // se puede leer/escribir desde fuera
    saldo: u32,            // solo mediante métodos
}
```

💡 En tu `Carrito` original, `productos` era `pub`. En el manual es privado
y se expone con `agregar`, `cantidad`, `total` y `nombres`. Así quien usa el
carrito no puede dejarlo en un estado inválido (encapsulación).

En enums, si el enum es `pub`, **todas sus variantes** lo son.

## Rutas y `use`

```rust
crate::tienda::Carrito       // ruta absoluta desde la raíz del crate actual
super::Cuenta                // el módulo padre
self::auditoria              // el módulo actual
manual_rust::tienda          // desde OTRO crate: por su nombre

use manual_rust::tienda::{self, Carrito};   // varios a la vez
use std::collections::HashMap;
use std::io::Result as IoResult;            // renombrar
pub use carrito::Carrito;                   // REEXPORTAR (acorta rutas públicas)
```

Convención: para **funciones** importa el módulo padre (`tienda::avisos::bienvenida()`,
así se ve de dónde viene); para **tipos** importa el tipo (`Carrito`).

## Workspaces 📓

```toml
# manual-rust/Cargo.toml
[package]
name = "manual_rust"

[workspace]
members = ["utilidades"]

[dev-dependencies]
utilidades = { path = "utilidades" }   # dependencia local por ruta
```

- Un solo `Cargo.lock` y una sola carpeta `target/` para todos los miembros.
- `cargo test --workspace` prueba todos los paquetes.
- `cargo run -p utilidades` / `cargo test -p utilidades` actúa sobre uno.

📓 En `mi_app`, `utilidades` estaba **dentro** de la carpeta pero no se
declaraba como miembro ni como dependencia, así que `main.rs` no podía usarla.
Aquí está conectada de las dos formas.

## Crates externos

```bash
cargo add rand            # añade a [dependencies] la última versión
cargo add serde --features derive
cargo add --dev pretty_assertions   # solo para tests/ejemplos
```

Busca crates en [crates.io](https://crates.io) y su documentación en [docs.rs](https://docs.rs).

## Ejercicios

1. Añade un submódulo `tienda::descuentos` con `pub fn aplicar(c: &Carrito, p: Porcentaje) -> f64`
   (reutiliza `crate::porcentaje::Porcentaje`).
2. Haz `pub(crate)` alguna función de `tienda` y comprueba que el ejemplo 13 ya
   no puede llamarla.
3. Crea un tercer miembro del workspace: `cargo new --lib formatos` dentro de
   `manual-rust/`, añádelo a `members` y úsalo desde un ejemplo.
