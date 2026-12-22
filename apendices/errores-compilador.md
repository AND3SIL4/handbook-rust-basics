# Apéndice B · Errores del compilador más frecuentes

[Índice](../README.md)

Para cualquier código: `rustc --explain E0382` da una explicación larga con ejemplos.

| Código | Mensaje (resumido) | Causa típica | Solución habitual | Cap. |
|---|---|---|---|---|
| **E0308** | mismatched types | `;` al final de la expresión de retorno; ramas de `if` con tipos distintos | Quita el `;`; unifica tipos; usa `as` | 1 |
| **E0384** | cannot assign twice to immutable variable | Falta `mut` | `let mut x` | 1 |
| **E0382** | borrow of moved value | Usar una variable después de moverla (asignación, paso a función, método con `self`) | Presta (`&x`), clona (`.clone()`) o reorganiza | 2, 6 |
| **E0499** | cannot borrow as mutable more than once | Dos `&mut` vivos a la vez | Acorta el primer préstamo; divide el dato (`split_at_mut`) | 2 |
| **E0502** | cannot borrow as mutable because it is also borrowed as immutable | Leer con `&` y modificar a la vez (p. ej. `push` mientras tienes `&v[0]`) | Termina de usar la `&` antes; copia el valor que necesitas | 2 |
| **E0596** | cannot borrow as mutable | Llamar a un método `&mut self` en una variable sin `mut` | `let mut` | 2, 3 |
| **E0106** | missing lifetime specifier | Struct con referencia o función que devuelve referencia con varias entradas | Añade `<'a>` o devuelve un valor con dueño | 8 |
| **E0597** | does not live long enough | Una referencia sobrevive a su dato | Alarga la vida del dato o devuelve un valor con dueño | 8 |
| **E0373** | closure may outlive the current function | Closure devuelto o enviado a un hilo que toma prestado | `move` | 9, 12 |
| **E0369** | binary operation cannot be applied to type `T` | Genérico sin trait bound | `T: PartialOrd` / `T: Add` … | 6 |
| **E0277** | the trait bound `X: Y` is not satisfied | Falta implementar un trait (`Display`, `Debug`…); o `Rc` enviado a un hilo (`Send`) | `#[derive]`, `impl`, o `Arc`/`Mutex` | 7, 12 |
| **E0599** | no method named `x` found | Falta `use` del trait; método en un `impl` para otro tipo concreto | `use Trait;`, revisa el tipo | 6, 7 |
| **E0004** | non-exhaustive patterns | `match` sin cubrir todas las variantes | Añade el caso o `_ =>` | 3 |
| **E0616** / **E0603** | field / item is private | Acceso a algo sin `pub` | Usa un método público o añade `pub` | 13 |
| **E0425** / **E0433** | cannot find value / failed to resolve | Falta `use` o `mod`, o hay una errata | Añade `use`/`mod` | 13 |

## Pánicos frecuentes (💥 en ejecución)

| Mensaje | Causa |
|---|---|
| `index out of bounds` | `v[i]` con `i >= len` → usa `v.get(i)` |
| `called Option::unwrap() on a None value` | `unwrap` sobre `None` → `match`, `if let`, `?`, `unwrap_or` |
| `called Result::unwrap() on an Err value` | ídem con `Result` |
| `byte index N is not a char boundary` | Cortar un `&str` por la mitad de un carácter UTF-8 |
| `already borrowed: BorrowMutError` | Dos `borrow_mut()` de un `RefCell` a la vez |
| `attempt to add with overflow` | Desbordamiento (solo en modo debug) → `checked_add`, `saturating_add`, `wrapping_add` |

## Consejos

1. **Lee el error entero**, de arriba abajo. Rust suele indicar *dónde* se movió
   o se prestó algo, y muchas veces propone la solución (`help: …`).
2. **Arregla el primer error primero.** Los siguientes suelen ser consecuencia.
3. `cargo clippy` detecta patrones mejorables que compilan pero no son idiomáticos.
4. Si peleas mucho con el borrow checker, normalmente el diseño pide **otra
   estructura de propiedad**: devolver valores en lugar de referencias, usar
   índices en lugar de punteros, o separar los datos que se mutan.
