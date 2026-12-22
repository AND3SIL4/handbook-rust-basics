# 8 · Lifetimes

[Índice](../README.md) · ← [7 · Traits](07-traits.md) · Siguiente → [9 · Closures](09-closures.md)

> ▶️ `cargo run --example 08_lifetimes` · 📄 [`examples/08_lifetimes.rs`](../examples/08_lifetimes.rs)
> 📓 De tus notas: `_crates_main.rs`. **A pesar del nombre, trata de lifetimes**
> (`Resaltado<'a>`, `Extracto<'a>`). Los crates están en el capítulo 13.

## La idea

Un *lifetime* es el tramo de código durante el cual una referencia es válida.
El compilador ya los calcula siempre; las anotaciones `'a` solo sirven para
**describir relaciones** cuando él no puede deducirlas.

> Las anotaciones **no cambian** cuánto vive nada. Solo le *dicen* al compilador
> qué referencias dependen de cuáles, para que pueda comprobarlo.

## Structs que guardan referencias 📓

```rust
struct Resaltado<'a> {
    texto: &'a str,
}
```

Se lee: *"un `Resaltado` no puede vivir más que el texto al que apunta"*.
Sin `'a`: `error[E0106]: missing lifetime specifier`.

```rust
impl<'a> Resaltado<'a> {
    fn primera_palabra(&self) -> &'a str { … }
}
```

💡 Matiz sobre el original: tu versión devolvía `-> &str`, que por elisión
significa "vive lo que vive `&self`". Con `-> &'a str` el resultado vive lo que
vive el **texto original**, y puede sobrevivir al `Resaltado`:

```rust
let palabra;
{
    let r = Resaltado { texto: primera_frase };
    palabra = r.primera_palabra();
}                               // `r` muere aquí…
println!("{palabra}");          // …pero `palabra` apunta a `libro`: ✅ con 'a
```

Con `-> &str` este código **no** compilaría.

### `'_` en implementaciones

```rust
impl fmt::Display for Extracto<'_> { … }   // "hay un lifetime, no necesito nombrarlo"
```

## Funciones: el ejemplo clásico

```rust
fn mas_larga<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}
```

Con dos referencias de entrada, el compilador no sabe de cuál sale el
resultado. `'a` dice: *"el resultado es válido mientras **ambas** lo sean"*
(es decir, lo que viva la más corta).

```rust
let a = String::from("cangrejo");
let resultado;
{
    let b = String::from("pez");
    resultado = mas_larga(&a, &b);
}
println!("{resultado}");   // ❌ E0597: `b` does not live long enough
```

Aunque aquí "ganó" `a`, el compilador razona con el **peor caso**.

## Reglas de elisión

Por estas reglas casi nunca escribes lifetimes:

1. Cada referencia de entrada recibe su propio lifetime.
2. Si hay **una sola** referencia de entrada, la salida recibe ese lifetime.
3. Si una entrada es `&self` o `&mut self`, la salida recibe el de `self`.

Si tras aplicarlas la salida sigue sin lifetime, toca anotarlo.

## `'static`

Vive durante todo el programa. Los literales de texto son `&'static str`.

⚠️ Si el compilador sugiere `'static`, casi nunca es la solución. Normalmente
significa que deberías **devolver un valor con dueño** (`String` en vez de `&str`).

## ¿Cuándo usar referencias en structs?

- ✅ Vistas temporales y baratas sobre datos que ya existen (parsers, iteradores).
- ❌ Datos que el struct debe conservar a largo plazo: usa `String`/`Vec` y
  ahórrate los lifetimes.

## Ejercicios

1. Escribe `fn palabra_mas_larga<'a>(texto: &'a str) -> &'a str`. ¿Hace falta
   la anotación? (pista: regla 2).
2. Crea `struct Parser<'a> { entrada: &'a str, pos: usize }` con
   `fn siguiente_palabra(&mut self) -> Option<&'a str>`.
3. Cambia `primera_palabra` a `-> &str` y comprueba qué parte de `main` deja de compilar.
