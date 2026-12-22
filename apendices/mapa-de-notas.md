# Apéndice A · Mapa de tus notas originales

[Índice](../README.md)

Dónde quedó cada archivo de `basics/` y `mi_app/`, y qué se corrigió o mejoró.
Los originales **no se han modificado**.

| Original | Contenido | Ahora en | Capítulo |
|---|---|---|---|
| `basics/src/_main.rs` | `retirar` + `ErrorRetirada` | `examples/05_errores.rs` §1 | [5](../capitulos/05-errores.md) |
| `basics/src/_errores_main.rs` | `validar` + `ErrorPassword` | `examples/05_errores.rs` §2 | [5](../capitulos/05-errores.md) |
| `basics/src/_generics_main.rs` | `mayor`, `Punto<T>`, `Punto<T,U>` | `examples/06_genericos.rs` | [6](../capitulos/06-genericos.md) |
| `basics/src/_traits_main.rs` | `Forma`, `Box<dyn Forma>` | `examples/07_traits.rs` | [7](../capitulos/07-traits.md) |
| `basics/src/_crates_main.rs` | `Resaltado<'a>`, `Extracto<'a>` | `examples/08_lifetimes.rs` | [8](../capitulos/08-lifetimes.md) |
| `basics/src/_closures_main.rs` | validador, `unwrap_or_else`, `repetir`, `aplicar` | `examples/09_closures.rs` (+ §3 de `05_errores.rs`) | [9](../capitulos/09-closures.md) |
| `basics/src/_iterators_main.rs` | `Fibonacci`, `Contador` | `examples/10_iteradores.rs` | [10](../capitulos/10-iteradores.md) |
| `basics/src/_smart_pointers_main.rs` | `Rc<RefCell<Vec<String>>>` | `examples/11_smart_pointers.rs` §3 | [11](../capitulos/11-smart-pointers.md) |
| `basics/src/_concurrency_main.rs` | `Arc<Mutex>`, `thread::scope` | `examples/12_concurrencia.rs` | [12](../capitulos/12-concurrencia.md) |
| `basics/src/main.rs` | `Porcentaje` + `should_panic` + doc test `sumar` | `src/porcentaje.rs`, `src/calculadora.rs` | [3](../capitulos/03-structs-enums.md), [14](../capitulos/14-testing.md) |
| `basics/src/test/tests.rs` | (vacío) | — | [14](../capitulos/14-testing.md) |
| `mi_app/src/main.rs` | trait `Saludo` por defecto, `Ferris` | `examples/07_traits.rs` §4 | [7](../capitulos/07-traits.md) |
| `mi_app/src/tienda.rs` + `tienda/*.rs` | módulos | `src/tienda.rs`, `src/tienda/` | [13](../capitulos/13-modulos-crates-workspaces.md) |
| `mi_app/utilidades/` | crate de librería | `utilidades/` (miembro del workspace) | [13](../capitulos/13-modulos-crates-workspaces.md) |

## Correcciones y mejoras

| Dónde | Problema | Solución |
|---|---|---|
| `_generics_main.rs` | Falta `;` en `let another = q.intercambiar()` → no compila | Añadido; además `q` se movía, así que se usa el nuevo valor |
| `_errores_main.rs` | `password.len()` cuenta **bytes**: `"año1234"` (7 letras) pasaba el mínimo de 8 | `chars().count()` + test |
| `_errores_main.rs` | `contiene_numeros` recorre todo y devuelve `u8` (podría desbordar con >255 dígitos) | `chars().any(\|c\| c.is_ascii_digit())` |
| `_main.rs` | Errata `CandidadCero` | `CantidadCero` |
| `_crates_main.rs` | El nombre del archivo dice "crates" pero trata de lifetimes | Capítulo 8 (lifetimes); crates en el 13 |
| `_crates_main.rs` | `primera_palabra(&self) -> &str` ata el resultado a `self` | `-> &'a str`, explicado en el capítulo 8 |
| `main.rs` | El doc test de `sumar` estaba en un binario y apuntaba a un crate `calculadora` inexistente: nunca se ejecutaba | Movido a la librería (`src/calculadora.rs`), se ejecuta con `cargo test` |
| `main.rs` | `Porcentaje::new` no era `pub` (warning de código sin usar) | `pub` + `try_new` que devuelve `Result` |
| `mi_app` | `utilidades` no era miembro del workspace ni dependencia | Conectado en `Cargo.toml` |
| `carrito.rs` | `productos` público: cualquiera podía romper el carrito | Campo privado + métodos |
| varios | `-> ()` explícito, `return x;` al final | Omitidos (estilo idiomático) |
| `_traits_main.rs` | Bucle con acumulador en `area_total` | `iter().map(..).sum()` |
| todos | Variantes alternativas comentadas, imposibles de ejecutar | Cada una es una función llamada desde `main` |
