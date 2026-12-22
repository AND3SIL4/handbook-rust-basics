# 1 · Fundamentos

[Índice](../README.md) · ← [0 · Cómo usar](00-como-usar.md) · Siguiente → [2 · Ownership](02-ownership.md)

> ▶️ `cargo run --example 01_fundamentos` · 📄 [`examples/01_fundamentos.rs`](../examples/01_fundamentos.rs)
> ➕ Capítulo añadido: tus notas empezaban directamente en errores y genéricos.

## Variables

```rust
let x = 5;            // inmutable por defecto
let mut y = 5;        // mutable
y += 1;
let x = x * 2;        // shadowing: nueva variable con el mismo nombre
const MAX: u32 = 100; // constante: tipo obligatorio, MAYÚSCULAS
```

- **Inmutable por defecto** no es una limitación: hace explícito qué cambia.
  Si no necesitas `mut`, el compilador te avisa (`unused_mut`).
- **Shadowing ≠ mut.** Con shadowing creas una variable *nueva*, que incluso
  puede cambiar de tipo (`let espacios = espacios.len();`).

## Tipos

| Categoría | Tipos | Notas |
|---|---|---|
| Enteros con signo | `i8 i16 i32 i64 i128 isize` | `i32` es el de por defecto |
| Enteros sin signo | `u8 u16 u32 u64 u128 usize` | `usize` = índices y longitudes |
| Flotantes | `f32 f64` | `f64` por defecto |
| Otros | `bool`, `char` | `char` es Unicode (4 bytes): `'🦀'` |
| Tupla | `(i32, f64, &str)` | acceso con `.0`, `.1`… |
| Array | `[i32; 3]` | tamaño fijo; para tamaño variable usa `Vec` |

⚠️ Rust **nunca** convierte números implícitamente: `edad as f64`.

## Expresiones vs sentencias

Casi todo es una expresión: `if`, `match`, `loop` y los bloques `{}` devuelven valor.

```rust
fn cuadrado(n: i32) -> i32 {
    n * n      // sin `;` → es el valor devuelto
}
```

⚠️ Si añades `;` al final (`n * n;`) la función devuelve `()` y obtienes
`error[E0308]: mismatched types`. Es el error más común de las primeras semanas.

`return` existe, pero se usa solo para **salir antes** (ver capítulo 5). Para el
valor final, la última expresión es lo idiomático. 💡 Tus notas usaban
`return Punto { ... };` al final de una función: funciona, pero se suele omitir.

## Control de flujo

```rust
let estado = if n < 0 { "negativo" } else { "positivo" }; // if como expresión

let r = loop { break 42; };          // loop puede devolver valor
while n > 0 { n -= 1; }
for i in 0..3 { }                     // 0, 1, 2
for i in 0..=3 { }                    // 0, 1, 2, 3
for (i, x) in lista.iter().enumerate() { }

let texto = match nota {
    10 => "perfecto",
    7..=9 => "notable",
    5 | 6 => "aprobado",
    _ => "suspenso",                  // `match` debe cubrir TODOS los casos
};
```

## Formateo

| Sintaxis | Resultado |
|---|---|
| `{}` / `{nombre}` | Display (para humanos) |
| `{:?}` / `{:#?}` | Debug (para programadores) / Debug multilínea |
| `{:.2}` | 2 decimales |
| `{:>8}` `{:<8}` `{:^8}` | alinear derecha / izquierda / centro |
| `{:02x}` | hexadecimal con 2 dígitos |

`println!` → stdout · `eprintln!` → stderr · `format!` → devuelve un `String`.

## Ejercicios

1. Escribe `fn es_bisiesto(anio: u32) -> bool` (divisible entre 4, salvo los
   divisibles entre 100 que no lo sean entre 400). Añade tests.
2. FizzBuzz del 1 al 30 usando `match` sobre la tupla `(n % 3, n % 5)`.
3. Convierte `temperaturas: [f64; 5]` de Celsius a Fahrenheit e imprime una
   tabla alineada con `{:>8.1}`.
4. Añade un `;` al final de `cuadrado` en el ejemplo y lee el error completo.
