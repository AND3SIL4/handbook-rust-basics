//! # Capítulo 11 — Smart pointers: Box, Rc, RefCell
//!
//! 📓 De tus notas: `basics/src/_smart_pointers_main.rs`
//!   • `type Tareas = Rc<RefCell<Vec<String>>>` → lista compartida y mutable
//!   • `Box<dyn Forma>` (de `_traits_main.rs`) también es un smart pointer
//! ➕ Añadido: Box para tipos recursivos, contador de referencias, Weak,
//!    pánico de RefCell, trait Drop.
//!
//! Ejecutar:  cargo run --example 11_smart_pointers
//! Teoría:    capitulos/11-smart-pointers.md

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

fn main() {
    println!("=== 1. Box<T>: un valor en el heap ===");
    box_basico();

    println!("\n=== 2. Rc<T>: varios dueños (solo lectura) ===");
    rc_basico();

    println!("\n=== 3. Rc<RefCell<T>>: varios dueños + mutación ===");
    lista_de_tareas();

    println!("\n=== 4. RefCell vigila las reglas en tiempo de ejecución ===");
    refcell_reglas();

    println!("\n=== 5. Weak<T>: referencias que no mantienen vivo ===");
    weak_basico();

    println!("\n=== 6. Drop: código al liberar ===");
    {
        let _a = Ruidoso("A");
        let _b = Ruidoso("B");
        println!("  saliendo del bloque…");
    } // se liberan en orden INVERSO: B, luego A
}

// ── 1. Box ───────────────────────────────────────────────────────────────

/// Un tipo recursivo necesita Box: sin él, `Lista` tendría tamaño infinito
/// (una Lista contiene una Lista que contiene una Lista…). Box tiene tamaño
/// fijo (un puntero), así que rompe la recursión.
#[derive(Debug)]
enum Lista {
    Nodo(i32, Box<Lista>),
    Fin,
}

impl Lista {
    fn suma(&self) -> i32 {
        match self {
            Lista::Nodo(valor, resto) => valor + resto.suma(),
            Lista::Fin => 0,
        }
    }
}

fn box_basico() {
    let b = Box::new(5); // el 5 vive en el heap, `b` (el puntero) en el stack
    println!("b = {b}, *b + 1 = {}", *b + 1);

    use Lista::{Fin, Nodo};
    let lista = Nodo(1, Box::new(Nodo(2, Box::new(Nodo(3, Box::new(Fin))))));
    println!("{lista:?} → suma {}", lista.suma());
    // Otros usos de Box: Box<dyn Trait> (cap. 7) y mover datos grandes sin copiarlos.
}

// ── 2. Rc ────────────────────────────────────────────────────────────────

fn rc_basico() {
    let original = Rc::new(String::from("dato compartido"));
    println!("strong_count = {}", Rc::strong_count(&original));
    {
        // Rc::clone NO copia el String: solo incrementa un contador (barato).
        // Se prefiere `Rc::clone(&x)` a `x.clone()` para que se note.
        let copia = Rc::clone(&original);
        println!(
            "copia ve: '{copia}', strong_count = {}",
            Rc::strong_count(&original)
        );
    }
    println!(
        "tras el bloque, strong_count = {}",
        Rc::strong_count(&original)
    );
    // El String se libera cuando el contador llega a 0.
}

// ── 3. Rc<RefCell<T>> ────────────────────────────────────────────────────

/// Alias para no repetir el tipo completo.
type Tareas = Rc<RefCell<Vec<String>>>;

fn nueva_lista() -> Tareas {
    Rc::new(RefCell::new(Vec::new()))
}

/// Recibe `&Tareas` (una referencia INMUTABLE) y aun así modifica el Vec:
/// eso es la *mutabilidad interior* que da RefCell.
fn anotar(tareas: &Tareas, tarea: &str) {
    tareas.borrow_mut().push(String::from(tarea));
}

fn cuantas(tareas: &Tareas) -> usize {
    tareas.borrow().len()
}

fn lista_de_tareas() {
    let lista = nueva_lista();
    let ana = Rc::clone(&lista); // ana, luis y lista apuntan al MISMO Vec
    let luis = Rc::clone(&lista);

    anotar(&ana, "Comprar pan");
    anotar(&luis, "Pasear a Ferris");
    anotar(&ana, "Estudiar Rust");

    println!("Tareas: {}", cuantas(&lista));
    println!("{:?}", lista.borrow());
    println!("dueños: {}", Rc::strong_count(&lista));
}

fn refcell_reglas() {
    let celda = RefCell::new(vec![1, 2, 3]);

    // Las mismas reglas que & y &mut, pero comprobadas AL EJECUTAR:
    {
        let r1 = celda.borrow();
        let r2 = celda.borrow(); // ✅ varias lecturas
        println!("r1 = {r1:?}, r2 = {r2:?}");
        // let w = celda.borrow_mut(); // 💥 PANIC: already borrowed
        // try_borrow_mut devuelve Result en vez de entrar en pánico:
        println!(
            "try_borrow_mut mientras hay lectores → {:?}",
            celda.try_borrow_mut().is_err()
        );
    } // r1 y r2 se liberan aquí
    celda.borrow_mut().push(4); // ✅ ya no hay lectores
    println!("ahora: {:?}", celda.borrow());

    // Cell<T>: para tipos Copy, sin préstamos (get/set)
    let visitas = Cell::new(0);
    visitas.set(visitas.get() + 1);
    println!("Cell visitas = {}", visitas.get());
}

// ── 5. Weak ──────────────────────────────────────────────────────────────

/// Árbol padre ↔ hijos. Si ambos usaran Rc habría un CICLO y nunca se
/// liberarían (fuga de memoria). El hijo apunta al padre con Weak.
#[derive(Debug)]
struct Nodo {
    nombre: String,
    padre: RefCell<Weak<Nodo>>,
    hijos: RefCell<Vec<Rc<Nodo>>>,
}

fn weak_basico() {
    let hoja = Rc::new(Nodo {
        nombre: "hoja".into(),
        padre: RefCell::new(Weak::new()),
        hijos: RefCell::new(vec![]),
    });
    let raiz = Rc::new(Nodo {
        nombre: "raíz".into(),
        padre: RefCell::new(Weak::new()),
        hijos: RefCell::new(vec![Rc::clone(&hoja)]),
    });
    *hoja.padre.borrow_mut() = Rc::downgrade(&raiz);

    // upgrade() devuelve Option<Rc<T>>: None si el valor ya se liberó
    let nombre_padre = hoja.padre.borrow().upgrade().map(|p| p.nombre.clone());
    println!("padre de la hoja: {nombre_padre:?}");
    println!("hijos de la raíz: {}", raiz.hijos.borrow().len());
    println!(
        "raíz: strong = {}, weak = {}",
        Rc::strong_count(&raiz),
        Rc::weak_count(&raiz)
    );
}

// ── 6. Drop ──────────────────────────────────────────────────────────────

struct Ruidoso(&'static str);

impl Drop for Ruidoso {
    fn drop(&mut self) {
        println!("  drop de {}", self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tareas_compartidas() {
        let l = nueva_lista();
        let otra = Rc::clone(&l);
        anotar(&otra, "x");
        assert_eq!(cuantas(&l), 1);
    }

    #[test]
    #[should_panic(expected = "already")]
    fn doble_prestamo_mutable_entra_en_panico() {
        let c = RefCell::new(0);
        let _a = c.borrow_mut();
        let _b = c.borrow_mut();
    }

    #[test]
    fn lista_recursiva() {
        use Lista::*;
        assert_eq!(Nodo(5, Box::new(Nodo(5, Box::new(Fin)))).suma(), 10);
    }
}
