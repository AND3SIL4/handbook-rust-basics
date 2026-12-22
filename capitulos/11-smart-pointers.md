# 11 · Smart pointers: Box, Rc, RefCell

[Índice](../README.md) · ← [10 · Iteradores](10-iteradores.md) · Siguiente → [12 · Concurrencia](12-concurrencia.md)

> ▶️ `cargo run --example 11_smart_pointers` · 📄 [`examples/11_smart_pointers.rs`](../examples/11_smart_pointers.rs)
> 📓 De tus notas: `_smart_pointers_main.rs` (`Rc<RefCell<Vec<String>>>`).

Un *smart pointer* es un struct que se comporta como un puntero (`Deref`) y
añade capacidades extra (`Drop`, conteo de referencias…). `String` y `Vec` ya
lo son.

## Resumen

| Tipo | Dueños | Mutación | Comprobación | Hilos |
|---|---|---|---|---|
| `Box<T>` | 1 | si eres dueño | compilación | ✅ |
| `Rc<T>` | varios | ❌ | — | ❌ |
| `RefCell<T>` | 1 | ✅ incluso con `&` | **ejecución** (💥 panic) | ❌ |
| `Rc<RefCell<T>>` | varios | ✅ | ejecución | ❌ |
| `Arc<Mutex<T>>` | varios | ✅ | ejecución (bloquea) | ✅ (capítulo 12) |

## `Box<T>`: un valor en el heap

Úsalo para:

1. **Tipos recursivos.** Su tamaño sería infinito sin un puntero:
   ```rust
   enum Lista { Nodo(i32, Box<Lista>), Fin }
   ```
2. **Trait objects**: `Box<dyn Forma>` 📓 (capítulo 7).
3. Mover datos grandes sin copiarlos.

## `Rc<T>`: varios dueños

*Reference Counted*. Cada `Rc::clone` incrementa un contador (barato, no copia
los datos); el valor se libera cuando el contador llega a 0.

```rust
let a = Rc::new(String::from("compartido"));
let b = Rc::clone(&a);           // se prefiere a `a.clone()` para que se note
Rc::strong_count(&a)             // 2
```

`Rc` solo da acceso de **lectura**: si varios dueños pudieran modificar, se
romperían las reglas del capítulo 2.

## `RefCell<T>`: mutabilidad interior

Mueve la regla "muchas `&` o una `&mut`" del compilador **al momento de
ejecución**:

```rust
let c = RefCell::new(vec![1]);
c.borrow();          // Ref<T>     ≈ &T
c.borrow_mut();      // RefMut<T>  ≈ &mut T
```

💥 Si la rompes, **pánico**: `already borrowed: BorrowMutError`. Usa
`try_borrow_mut()` si quieres un `Result`. Para tipos `Copy` sencillos existe
`Cell<T>` (`get` / `set`, sin préstamos).

## `Rc<RefCell<T>>`: el combo 📓

```rust
type Tareas = Rc<RefCell<Vec<String>>>;   // alias de tipo: muy buena idea

fn anotar(tareas: &Tareas, tarea: &str) {
    tareas.borrow_mut().push(String::from(tarea));
}

let lista = nueva_lista();
let ana  = Rc::clone(&lista);
let luis = Rc::clone(&lista);
anotar(&ana, "Comprar pan");
anotar(&luis, "Pasear a Ferris");
// lista, ana y luis ven las mismas tareas
```

Fíjate en que `anotar` recibe `&Tareas`, una referencia **inmutable**, y aun
así modifica el `Vec`: eso es la mutabilidad interior.

⚠️ No lo uses por defecto. Si puedes reorganizar el código para tener un único
dueño y pasar `&mut`, será más simple y los errores aparecerán al compilar.

## `Weak<T>`: evitar ciclos

Si A tiene un `Rc` a B y B un `Rc` a A, el contador nunca llega a 0 y hay una
**fuga de memoria**. La solución es que una de las direcciones (normalmente
hijo → padre) use `Weak`:

```rust
padre: RefCell<Weak<Nodo>>
*hoja.padre.borrow_mut() = Rc::downgrade(&raiz);
hoja.padre.borrow().upgrade()   // Option<Rc<Nodo>>: None si ya se liberó
```

## `Drop`

```rust
impl Drop for Ruidoso {
    fn drop(&mut self) { println!("drop de {}", self.0); }
}
```

Se ejecuta automáticamente al salir de ámbito, en orden **inverso** a la
creación. Para soltar algo antes de tiempo: `drop(valor)`.

## Ejercicios

1. Añade `fn completar(tareas: &Tareas, indice: usize) -> Option<String>`.
2. Convierte `Tareas` en un struct `ListaCompartida` con métodos, ocultando el
   `Rc<RefCell<…>>` dentro.
3. Escribe un test que demuestre que `Weak::upgrade` devuelve `None` después de
   hacer `drop` del último `Rc`.
4. Implementa `fn longitud(&self) -> usize` para `Lista` de forma recursiva.
