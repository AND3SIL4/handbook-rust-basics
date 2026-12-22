# Apéndice C · Chuleta (cheat sheet)

[Índice](../README.md)

## Cargo

```bash
cargo new nombre [--lib]     cargo build [--release]     cargo run [--example X]
cargo check                  cargo test [filtro]          cargo fmt / cargo clippy
cargo add crate              cargo doc --open             cargo run -p miembro
```

## Sintaxis básica

```rust
let x = 5;  let mut y: u32 = 0;  const MAX: usize = 10;
fn f(a: i32, b: &str) -> String { format!("{a}{b}") }
if c { … } else if d { … } else { … }
for i in 0..n { }  while c { }  loop { break v; }
match x { 1 | 2 => …, 3..=9 => …, n if n < 0 => …, _ => … }
if let Some(v) = opt { }      let Some(v) = opt else { return };
```

## Tipos y propiedad

| Quiero… | Usa |
|---|---|
| Texto con dueño / prestado | `String` / `&str` |
| Lista con dueño / prestada | `Vec<T>` / `&[T]` |
| Valor que puede faltar | `Option<T>` |
| Operación que puede fallar | `Result<T, E>` |
| Leer sin tomar posesión | `&T` |
| Modificar sin tomar posesión | `&mut T` |
| Dato en el heap / tipo recursivo | `Box<T>` |
| Colección de tipos distintos con un trait común | `Vec<Box<dyn Trait>>` |
| Varios dueños (1 hilo) | `Rc<T>` (+ `RefCell<T>` para mutar) |
| Varios dueños (varios hilos) | `Arc<T>` (+ `Mutex<T>` / `RwLock<T>`) |

## Firmas de métodos

```rust
fn new(…) -> Self          // constructor (función asociada)
fn get(&self) -> &T        // leer
fn set(&mut self, v: T)    // modificar
fn into_x(self) -> X       // consumir/convertir
```

## Option / Result

```rust
x?                          x.unwrap_or(d)          x.unwrap_or_else(|| d)
x.map(|v| …)                x.and_then(|v| …)       x.ok_or(e)   r.ok()
x.is_some() / is_none()     r.is_ok() / is_err()    x.expect("por qué no falla")
```

## Iteradores

```rust
v.iter() / iter_mut() / into_iter()
.map  .filter  .filter_map  .enumerate  .zip  .take  .skip  .rev  .chain  .flat_map
.collect::<Vec<_>>()  .sum::<i32>()  .count()  .min()  .max()  .find()  .any()  .all()  .fold(init, |acc, x| …)
```

## Traits

```rust
trait T { fn a(&self) -> i32; fn b(&self) -> i32 { self.a() * 2 } }
impl T for Tipo { fn a(&self) -> i32 { 1 } }
fn usa(x: &impl T)            // estático
fn usa<X: T + Debug>(x: &X)   // estático con varios bounds
fn usa(x: &dyn T)             // dinámico
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
```

## Closures

```rust
|x| x + 1        move |x| x + n        Fn (lee) · FnMut (modifica) · FnOnce (consume)
fn f(g: impl Fn(i32) -> i32)          fn fabrica() -> impl Fn(i32) -> i32 { move |x| … }
```

## Errores personalizados

```rust
#[derive(Debug)] enum MiError { A, B(String) }
impl fmt::Display for MiError { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { … } }
impl std::error::Error for MiError {}
impl From<OtroError> for MiError { fn from(e: OtroError) -> Self { … } }
```

## Tests

```rust
#[cfg(test)] mod tests { use super::*;
  #[test] fn t() { assert_eq!(a, b); }
  #[test] #[should_panic(expected = "msg")] fn p() { … }
  #[test] fn r() -> Result<(), E> { f()?; Ok(()) }
}
```
