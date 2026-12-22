# 2 · Ownership y borrowing

[Índice](../README.md) · ← [1 · Fundamentos](01-fundamentos.md) · Siguiente → [3 · Structs y enums](03-structs-enums.md)

> ▶️ `cargo run --example 02_ownership` · 📄 [`examples/02_ownership.rs`](../examples/02_ownership.rs)
> ➕ Capítulo añadido. Tus notas usan `&str`, `&self`, `&mut`, `move` y `.clone()`
> en todas partes; este es el capítulo que explica **por qué**.

## Las tres reglas de ownership

1. Cada valor tiene **un único dueño** (una variable).
2. Cuando el dueño sale de ámbito, el valor **se libera** (`drop`) automáticamente.
3. La propiedad se puede **mover** a otra variable; la original queda inválida.

Así Rust gestiona la memoria **sin recolector de basura y sin `free()` manual**.

## Move, Copy y Clone

```rust
let a = String::from("Ferris");
let b = a;              // MOVE: `a` ya no es válida
// println!("{a}");     // ❌ E0382: borrow of moved value

let x = 5;
let y = x;              // COPY: los tipos simples del stack se copian

let d = String::from("hola");
let e = d.clone();      // CLONE: copia profunda explícita (tiene coste)
```

| | ¿Qué pasa al asignar? | Tipos |
|---|---|---|
| **Move** | el dueño cambia | `String`, `Vec`, `Box`, structs con esos campos… |
| **Copy** | se duplica bit a bit | enteros, flotantes, `bool`, `char`, `&T`, tuplas/arrays de Copy |
| **Clone** | duplicado explícito con `.clone()` | casi todo lo que implemente `Clone` |

Pasar un valor a una función **también lo mueve** (o lo copia).

## Borrowing: referencias

En vez de mover, puedes **prestar**:

```rust
fn longitud(s: &String) -> usize { s.len() }            // préstamo de lectura
fn exclamar(s: &mut String) { s.push('!'); }            // préstamo de escritura

let mut saludo = String::from("Hola");
let n = longitud(&saludo);
exclamar(&mut saludo);
```

### La regla de oro del borrow checker

> En cada momento puedes tener **muchas `&T`** *o* **una sola `&mut T`**, nunca ambas.

Es lo que evita, *en compilación*, los "data races" y los punteros colgantes:

```rust
let mut v = vec![1, 2, 3];
let primero = &v[0];
v.push(4);              // ❌ E0502: push puede mover el vector en memoria
println!("{primero}");  //    y `primero` apuntaría a memoria liberada
```

Un préstamo dura **hasta su último uso** (*Non-Lexical Lifetimes*), no hasta el
final del bloque. Por eso esto sí compila:

```rust
let r1 = &v;
println!("{r1:?}");     // último uso de r1
let r2 = &mut v;        // ✅
```

## Slices

Un slice es una referencia a **una parte** de una colección:

```rust
let texto = String::from("Rust es rápido");
let palabra: &str = &texto[0..4];        // "Rust"
let nums = [10, 20, 30, 40];
let medio: &[i32] = &nums[1..3];         // [20, 30]
```

⚠️ Los índices de `&str` son de **bytes**: `&"año"[0..2]` entra en pánico porque
corta la `ñ` por la mitad. Usa `.chars()` o métodos como `split`.

## `String` vs `&str`

| | `String` | `&str` |
|---|---|---|
| ¿Dueño? | Sí | No, es un préstamo |
| ¿Puede crecer? | Sí (`push_str`) | No |
| Literales | — | `"hola"` es `&'static str` |
| En parámetros | rara vez | **casi siempre** (acepta `&String` y literales) |

💡 Regla práctica: **parámetros `&str`, campos y valores devueltos `String`**
(salvo que devuelvas un trozo de una entrada; ver capítulo 8).

### `len()` cuenta bytes

```rust
"año".len()            // 4  (la ñ ocupa 2 bytes en UTF-8)
"año".chars().count()  // 3
```

📓 Esto afecta a tus notas: `validar` en `_errores_main.rs` usaba `len()`,
mientras que `crear_validador` en `_closures_main.rs` usaba `chars().count()`.
Ver capítulo 5.

## Ejercicios

1. Descomenta cada línea ❌ de `02_ownership.rs`, lee el error y vuelve a comentarla.
2. Escribe `fn ultima_palabra(s: &str) -> &str`.
3. Escribe `fn agregar_saludo(nombres: &mut Vec<String>)` que añada `"Hola, "`
   al principio de cada nombre (pista: `for n in nombres.iter_mut()`).
4. ¿Por qué `fn primera(v: Vec<i32>) -> i32` es una mala firma? Reescríbela.
