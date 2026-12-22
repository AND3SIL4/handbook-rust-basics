# 9 · Closures

[Índice](../README.md) · ← [8 · Lifetimes](08-lifetimes.md) · Siguiente → [10 · Iteradores](10-iteradores.md)

> ▶️ `cargo run --example 09_closures` · 🧪 `cargo test --example 09_closures` · 📄 [`examples/09_closures.rs`](../examples/09_closures.rs)
> 📓 De tus notas: `_closures_main.rs`. Tenía cuatro ejercicios, tres de ellos
> comentados; en el ejemplo se ejecutan todos.

## Qué es un closure

Una función anónima que **captura** variables de su entorno.

```rust
let extra = 10;
let sumar_extra = |x| x + extra;     // captura `extra`
sumar_extra(5);                       // 15
```

Sintaxis, de más explícita a más corta:

```rust
let f = |x: i32| -> i32 { x + 1 };
let f = |x: i32| x + 1;
let f = |x| x + 1;                    // tipo inferido en el primer uso
```

## `Fn`, `FnMut`, `FnOnce`

El compilador elige automáticamente según **qué hace el closure con lo que captura**:

| Trait | El closure… | Se puede llamar | Ejemplo 📓 |
|---|---|---|---|
| `Fn` | solo **lee** | muchas veces | `\|x\| x + extra` |
| `FnMut` | **modifica** | muchas veces (necesita `mut`) | `\|\| total += 5` |
| `FnOnce` | **consume** (mueve) | una vez | `move \|\| nombre` |

Jerarquía: todo `Fn` es también `FnMut`, y todo `FnMut` es también `FnOnce`.

💡 **Al escribir una función que recibe un closure**, pide el trait más
permisivo que te sirva: `FnOnce` si lo llamas una vez, `FnMut` si lo llamas
varias veces, `Fn` solo si lo necesitas (por ejemplo, para compartirlo entre hilos).

### Recibir closures 📓

```rust
fn aplicar<T>(f: T, valor: i32) -> i32
where T: Fn(i32) -> i32,
{ f(valor) }

aplicar(|x| x + extra, 5);
aplicar(triple, 4);          // ¡una `fn` normal también cumple `Fn`!
```

```rust
fn repetir(veces: i32, mut accion: impl FnMut()) {   // `mut` necesario
    for _ in 0..veces { accion() }
}
let mut total = 0;
repetir(3, || total += 5);   // total == 15
```

💡 En tus notas aparecía `impl FnMut() -> ()` y `fn main() -> ()`. El `-> ()`
es redundante: se omite.

## `move`

`move` obliga al closure a **tomar posesión** de lo que captura en vez de
tomarlo prestado. Imprescindible cuando el closure **sobrevive** a las
variables capturadas:

### Devolver closures (fábricas) 📓

```rust
fn crear_validador(m: usize) -> impl Fn(&str) -> bool {
    move |x: &str| x.chars().count() >= m
}

let contrasena_valida = crear_validador(8);
let usuario_valido    = crear_validador(3);
```

Sin `move`, el closure tomaría prestado `m`, que muere al acabar
`crear_validador`: `error[E0373]: closure may outlive the current function`.

Un closure también puede tener **estado propio**:

```rust
fn contador_desde(inicio: u32) -> impl FnMut() -> u32 {
    let mut actual = inicio;
    move || { let id = actual; actual += 1; id }
}
```

Otros usos de `move`: hilos (`thread::spawn(move || …)`, capítulo 12).

## Guardar closures distintos juntos

Cada closure tiene un tipo **único y anónimo**, así que para guardarlos en un
`Vec` hace falta `dyn` (igual que con traits):

```rust
let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![
    Box::new(|x| x * 2),
    Box::new(|x| x * x),
];
```

## Closures en la librería estándar

Donde más se usan es en los iteradores (capítulo 10) y en los métodos de
`Option`/`Result` (capítulo 5):

```rust
configurado.unwrap_or_else(|| 8000)              // 📓
"abc".parse::<i32>().unwrap_or_else(|_| 0)       // 📓  `_` ignora el error
lista.iter().filter(|x| **x > 3)
lista.sort_by_key(|p| p.edad)
```

## Ejercicios

1. `fn componer(f: impl Fn(i32) -> i32, g: impl Fn(i32) -> i32) -> impl Fn(i32) -> i32`
   que devuelva `x ↦ g(f(x))`.
2. Crea `crear_multiplicador(n)` y úsalo en un `map`.
3. Escribe `fn reintentar<T, E>(intentos: u32, mut op: impl FnMut() -> Result<T, E>) -> Result<T, E>`.
4. Quita `move` de `crear_validador` y lee el error completo.
