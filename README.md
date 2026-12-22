# 🦀 Manual práctico de Rust

Un manual para aprender Rust **ejecutando código**. Cada capítulo combina una
explicación en Markdown con un programa comentado que puedes ejecutar,
modificar y romper, y con tests que comprueban que todo funciona.

Está construido a partir de mis notas y ejercicios de `basics/` y `mi_app/`
(📓), completados con el material necesario para cubrir el lenguaje de
principio a fin (➕). Todas las variantes que antes estaban comentadas ahora
se ejecutan.

```bash
cargo run --example 01_fundamentos            # ejecutar un capítulo
cargo test --workspace --all-targets          # todos los tests
cargo test --workspace --doc                  # doc tests
```

👉 Empieza por **[0 · Cómo usar este manual](capitulos/00-como-usar.md)**.

## Índice

### Parte I · Base

| # | Capítulo | Ejemplo | Origen |
|---|---|---|---|
| 0 | [Cómo usar este manual](capitulos/00-como-usar.md) | — | ➕ |
| 1 | [Fundamentos: variables, tipos, funciones, control de flujo](capitulos/01-fundamentos.md) | `01_fundamentos` | ➕ |
| 2 | [Ownership y borrowing](capitulos/02-ownership.md) | `02_ownership` | ➕ |
| 3 | [Structs, enums y pattern matching](capitulos/03-structs-enums.md) | `03_structs_enums` | ➕ 📓 |
| 4 | [Colecciones: Vec, String, HashMap](capitulos/04-colecciones.md) | `04_colecciones` | ➕ |

### Parte II · Rust idiomático

| # | Capítulo | Ejemplo | Origen |
|---|---|---|---|
| 5 | [Manejo de errores](capitulos/05-errores.md) | `05_errores` | 📓 |
| 6 | [Genéricos](capitulos/06-genericos.md) | `06_genericos` | 📓 |
| 7 | [Traits](capitulos/07-traits.md) | `07_traits` | 📓 |
| 8 | [Lifetimes](capitulos/08-lifetimes.md) | `08_lifetimes` | 📓 |
| 9 | [Closures](capitulos/09-closures.md) | `09_closures` | 📓 |
| 10 | [Iteradores](capitulos/10-iteradores.md) | `10_iteradores` | 📓 |

### Parte III · Avanzado

| # | Capítulo | Ejemplo | Origen |
|---|---|---|---|
| 11 | [Smart pointers: Box, Rc, RefCell](capitulos/11-smart-pointers.md) | `11_smart_pointers` | 📓 |
| 12 | [Concurrencia](capitulos/12-concurrencia.md) | `12_concurrencia` | 📓 |

### Parte IV · Proyectos reales

| # | Capítulo | Ejemplo | Origen |
|---|---|---|---|
| 13 | [Módulos, crates y workspaces](capitulos/13-modulos-crates-workspaces.md) | `13_modulos` + `src/` + `utilidades/` | 📓 |
| 14 | [Testing](capitulos/14-testing.md) | `14_testing` + tests en `src/` | 📓 |

### Apéndices

- **A** · [Mapa de las notas originales y correcciones](apendices/mapa-de-notas.md)
- **B** · [Errores del compilador más frecuentes](apendices/errores-compilador.md)
- **C** · [Chuleta](apendices/chuleta.md)
- **D** · [Glosario](apendices/glosario.md)

## Estructura

```text
manual-rust/
├── Cargo.toml        paquete `manual_rust` + raíz del workspace
├── capitulos/        teoría, un .md por tema
├── apendices/        chuleta, errores, glosario, mapa de notas
├── examples/         un programa ejecutable (con tests) por capítulo
├── src/              librería: calculadora, porcentaje, tienda (módulos + doc tests)
└── utilidades/       segundo crate del workspace
```

## Para seguir aprendiendo

- [The Rust Programming Language](https://doc.rust-lang.org/book/) (en español: [El libro de Rust](https://book.rustlang-es.org/))
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings): ejercicios pequeños en la terminal
- [Exercism, Rust track](https://exercism.org/tracks/rust)
- [Documentación de la librería estándar](https://doc.rust-lang.org/std/)

Requisitos: Rust 1.85+ (edición 2024). Probado con Rust 1.100.
