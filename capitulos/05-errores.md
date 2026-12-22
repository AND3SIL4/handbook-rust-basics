# 5 · Manejo de errores

[Índice](../README.md) · ← [4 · Colecciones](04-colecciones.md) · Siguiente → [6 · Genéricos](06-genericos.md)

> ▶️ `cargo run --example 05_errores` · 🧪 `cargo test --example 05_errores` · 📄 [`examples/05_errores.rs`](../examples/05_errores.rs)
> 📓 De tus notas: `_main.rs` (retirar dinero), `_errores_main.rs` (validar contraseña),
> `_closures_main.rs` (`unwrap_or_else`).

## Dos tipos de error

| | Recuperable | Irrecuperable |
|---|---|---|
| Herramienta | `Result<T, E>` | `panic!` |
| Ejemplo | el usuario pidió más dinero del que hay | un índice fuera de rango por un bug |
| Quién decide qué hacer | el que llama | nadie: el hilo termina |

```rust
enum Result<T, E> { Ok(T), Err(E) }
```

## Errores personalizados con `enum` 📓

```rust
enum ErrorRetirada {
    CantidadCero,
    SaldoInsuficiente { saldo: u32, pedido: u32 },  // variante con datos
}

fn retirar(saldo: u32, cantidad: u32) -> Result<u32, ErrorRetirada> {
    if cantidad == 0 { return Err(ErrorRetirada::CantidadCero); }
    if cantidad > saldo {
        return Err(ErrorRetirada::SaldoInsuficiente { saldo, pedido: cantidad });
    }
    Ok(saldo - cantidad)
}
```

¿Por qué un `enum` y no un `String`? Porque quien llama puede hacer `match` y
**reaccionar distinto a cada caso** (reintentar, pedir otra cantidad…), y el
compilador le obliga a contemplarlos todos.

### `Display` para mensajes legibles

```rust
impl fmt::Display for ErrorRetirada {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorRetirada::CantidadCero => write!(f, "No puedes retirar 0"),
            ErrorRetirada::SaldoInsuficiente { saldo, pedido } =>
                write!(f, "Tienes {saldo} y quieres retirar {pedido}"),
        }
    }
}
impl std::error::Error for ErrorRetirada {}   // opcional pero recomendable
```

`Debug` (`{:?}`) es para programadores; `Display` (`{}`) es para usuarios.

## 💡 Revisión de `validar` (contraseñas)

Tu versión original:

```rust
if password.len() < 8 { … }                  // ⚠️ cuenta BYTES
if contiene_numeros(password) == 0 { … }     // bucle manual que cuenta todos
```

Versión del manual:

```rust
if password.chars().count() < 8 { … }                    // cuenta caracteres
if !password.chars().any(|c| c.is_ascii_digit()) { … }   // para en el primero
```

Con `len()`, `"año1234"` (7 caracteres, 8 bytes) se aceptaría como
suficientemente larga. Hay un test que lo comprueba:
`password_con_enie_cuenta_caracteres`.

Otros detalles: `is_numeric()` acepta dígitos de cualquier alfabeto (por
ejemplo `'٣'`); `is_ascii_digit()` solo acepta `0-9`. Y si el valor no se
necesita, `any` expresa la intención mejor que contar.

## Métodos de rescate de `Option` / `Result`

| Método | Qué hace |
|---|---|
| `unwrap()` 💥 | valor o pánico |
| `expect("msg")` 💥 | valor o pánico con mensaje (mejor que `unwrap`) |
| `unwrap_or(x)` | valor o `x` |
| `unwrap_or_else(\|\| …)` 📓 | valor o resultado del closure (perezoso) |
| `unwrap_or_default()` | valor o `Default::default()` |
| `map(f)` | transforma el `Ok`/`Some` |
| `and_then(f)` | encadena otra operación que puede fallar |
| `ok()` | `Result` → `Option` |
| `ok_or(e)` / `ok_or_else(…)` | `Option` → `Result` |
| `is_ok()`, `is_err()`, `is_some()`, `is_none()` | comprobar |

## El operador `?`

```rust
let saldo: u32 = texto.parse()?;
```

significa: *"si es `Ok`, dame el valor; si es `Err`, devuelve el error YA desde
esta función"*. Solo se puede usar en funciones que devuelven `Result` (u `Option`).

### Convertir errores con `From`

`?` llama a `From::from` sobre el error, así que si implementas

```rust
impl From<ParseIntError> for ErrorApp { … }
impl From<ErrorRetirada> for ErrorApp { … }
```

puedes mezclar errores de distintas capas en una sola función:

```rust
fn procesar_linea(linea: &str) -> Result<u32, ErrorApp> {
    let saldo: u32 = …parse()?;          // ParseIntError → ErrorApp
    let restante = retirar(saldo, c)?;   // ErrorRetirada → ErrorApp
    Ok(restante)
}
```

### Atajo: `Box<dyn Error>`

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> { … }
```

Acepta cualquier error. Cómodo en `main`, scripts y prototipos; en librerías
es mejor un `enum` propio. En proyectos reales se usan los crates
[`thiserror`](https://docs.rs/thiserror) (para librerías) y
[`anyhow`](https://docs.rs/anyhow) (para aplicaciones).

## Ejercicios

1. Añade a `ErrorPassword` las variantes `SinMayusculas` y `ConEspacios`. Añade tests.
2. Haz que `validar` devuelva **todos** los problemas: `Result<(), Vec<ErrorPassword>>`.
3. Escribe `fn leer_edad(texto: &str) -> Result<u8, ErrorEdad>` con variantes
   `NoEsNumero(ParseIntError)` y `FueraDeRango(u8)`, usando `?` y `From`.
4. Cambia `main` del ejemplo para que devuelva `Result<(), Box<dyn Error>>`.
