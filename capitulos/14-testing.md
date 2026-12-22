# 14 · Testing

[Índice](../README.md) · ← [13 · Módulos y crates](13-modulos-crates-workspaces.md) · Apéndices → [Chuleta](../apendices/chuleta.md)

> 🧪 `cargo test --example 14_testing` · 📄 [`examples/14_testing.rs`](../examples/14_testing.rs)
> 📓 De tus notas: `basics/src/main.rs` (`#[should_panic]` y un doc test) y
> `utilidades/src/lib.rs` (`it_works`). Ahora viven en
> [`src/porcentaje.rs`](../src/porcentaje.rs), [`src/calculadora.rs`](../src/calculadora.rs)
> y [`utilidades/src/lib.rs`](../utilidades/src/lib.rs).

## Tests unitarios

Van en el **mismo archivo** que el código, en un módulo que solo se compila
con `cargo test`:

```rust
#[cfg(test)]
mod tests {
    use super::*;          // acceso a todo el módulo padre, incluso lo privado

    #[test]
    fn reponer_suma_al_existente() {
        let mut inv = inventario_de_prueba();
        inv.reponer("tuerca", 3);
        assert_eq!(inv.stock("tuerca"), Some(8));
    }
}
```

## Aserciones

| Macro | Comprueba |
|---|---|
| `assert!(cond)` | `cond` es `true` |
| `assert_eq!(a, b)` | `a == b` (muestra ambos valores si falla) |
| `assert_ne!(a, b)` | `a != b` |
| `assert!(matches!(x, Patron(_)))` | `x` encaja con un patrón |

Todas aceptan un mensaje extra: `assert!(n == 3, "esperaba 3, hay {n}")`.

`assert_eq!` exige que el tipo implemente `PartialEq` y `Debug`, una razón más
para hacer `#[derive(Debug, PartialEq)]` en tus enums de error.

## Esperar un pánico 📓

```rust
#[test]
#[should_panic(expected = "entre 0 y 100")]
fn porcentaje_mayor_de_100() {
    Porcentaje::new(101);
}
```

`expected` comprueba que el mensaje **contiene** ese texto, así el test no
pasa por un pánico equivocado.

## Tests que devuelven `Result`

```rust
#[test]
fn flujo_completo() -> Result<(), ErrorStock> {
    inv.vender("tuerca", 1)?;     // permite usar `?`
    Ok(())
}
```

## Doc tests 📓

Los bloques de código en comentarios `///` **se compilan y ejecutan** como tests:

````rust
/// Suma dos números.
///
/// ```
/// let total = manual_rust::calculadora::sumar(2, 3);
/// assert_eq!(total, 5);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 { a + b }
````

📓 En tus notas, este doc test estaba en `main.rs` (un crate **binario**) y
usaba `calculadora::sumar`, un crate que no existía: **nunca se ejecutaba**.
Los doc tests solo funcionan en crates de **librería**, y se refieren a ella por
su nombre (`manual_rust::…`), como lo haría un usuario externo.

Variantes de bloque: ` ```should_panic `, ` ```no_run ` (compila pero no
ejecuta), ` ```ignore `, ` ```text ` (no es código).

## Tests de integración

Carpeta `tests/` en la raíz del paquete. Cada archivo es un crate aparte que
solo ve la **API pública**:

```rust
// tests/tienda.rs
use manual_rust::tienda::Carrito;

#[test]
fn carrito_vacio() {
    assert_eq!(Carrito::new().cantidad(), 0);
}
```

## Ejecutar tests

```bash
cargo test                                 # librería + doc tests del paquete
cargo test --workspace --all-targets       # + ejemplos + utilidades
cargo test --example 14_testing            # solo un ejemplo
cargo test vender                          # solo tests cuyo nombre contiene "vender"
cargo test -- --nocapture                  # mostrar println!
cargo test -- --include-ignored            # incluir #[ignore]
cargo test -- --test-threads=1             # en serie
cargo test --doc                           # solo doc tests
```

## Ejercicios

1. Crea `tests/tienda.rs` con tres tests de integración para `Carrito`.
2. Añade un doc test a `Carrito::nombres`.
3. Escribe un test que falle a propósito y lee la salida de `assert_eq!`.
4. Para cada `Err` posible de `procesar_linea` (capítulo 5), escribe un test.
