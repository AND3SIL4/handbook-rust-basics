# Apéndice D · Glosario

[Índice](../README.md)

| Término | Significado | Cap. |
|---|---|---|
| **Borrow checker** | Parte del compilador que verifica las reglas de préstamos | 2 |
| **Borrowing (préstamo)** | Usar un valor a través de una referencia (`&T`, `&mut T`) sin tomar posesión | 2 |
| **Closure** | Función anónima que captura variables de su entorno | 9 |
| **Crate** | Unidad de compilación: un binario o una librería | 13 |
| **Deref** | Trait que permite usar `*x` y que un smart pointer se comporte como referencia | 11 |
| **Derive** | Atributo que genera implementaciones de traits automáticamente | 3 |
| **Drop** | Liberación automática de un valor al salir de ámbito; trait para personalizarla | 2, 11 |
| **Elisión de lifetimes** | Reglas por las que el compilador deduce lifetimes sin anotarlos | 8 |
| **Exhaustivo** | Un `match` que cubre todos los casos posibles | 3 |
| **Expresión** | Código que produce un valor (casi todo en Rust) | 1 |
| **Genérico** | Código parametrizado por tipos (`<T>`) | 6 |
| **Heap / Stack** | Memoria dinámica (tamaño variable, más lenta) / pila (tamaño fijo, muy rápida) | 2 |
| **Lifetime** | Tramo durante el cual una referencia es válida (`'a`) | 8 |
| **Monomorfización** | Generar una copia especializada del código genérico para cada tipo concreto | 6, 7 |
| **Move** | Transferir la propiedad de un valor a otra variable | 2 |
| **Mutabilidad interior** | Modificar datos a través de una referencia inmutable (`RefCell`, `Mutex`, `Cell`) | 11 |
| **Newtype** | Struct de un solo campo que envuelve otro tipo para darle reglas o traits propios | 3, 7 |
| **NLL** | *Non-Lexical Lifetimes*: un préstamo termina en su último uso, no al final del bloque | 2 |
| **Ownership (propiedad)** | Sistema por el que cada valor tiene un único dueño responsable de liberarlo | 2 |
| **Pánico (panic)** | Error irrecuperable que detiene el hilo actual | 5 |
| **Pattern matching** | Comparar un valor con la *forma* de patrones y extraer sus partes | 3 |
| **Prelude** | Elementos importados automáticamente (`Option`, `Vec`, `String`…) | — |
| **Regla del huérfano** | Solo puedes implementar un trait si el trait o el tipo son de tu crate | 7 |
| **Send / Sync** | Traits automáticos: se puede *mover* / *compartir* entre hilos | 12 |
| **Shadowing** | Declarar una variable nueva con el mismo nombre que otra | 1 |
| **Slice** | Referencia a una porción contigua: `&[T]`, `&str` | 2 |
| **Smart pointer** | Struct que actúa como puntero con capacidades extra (`Box`, `Rc`, `Arc`…) | 11 |
| **Trait** | Conjunto de métodos que un tipo se compromete a implementar | 7 |
| **Trait bound** | Restricción sobre un genérico: `T: Display` | 6 |
| **Trait object** | Valor de tipo `dyn Trait` detrás de un puntero; despacho dinámico | 7 |
| **Tipo asociado** | Tipo declarado dentro de un trait (`type Item;`) | 10 |
| **Unit `()`** | Tipo vacío: lo que devuelve una función "sin valor de retorno" | 1 |
| **vtable** | Tabla de punteros a métodos que usa `dyn Trait` para el despacho dinámico | 7 |
| **Workspace** | Conjunto de paquetes que comparten `Cargo.lock` y `target/` | 13 |
