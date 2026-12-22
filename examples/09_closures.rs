//! # Capítulo 9 — Closures
//!
//! 📓 De tus notas: `basics/src/_closures_main.rs` (4 ejercicios, 3 estaban
//! comentados; aquí se ejecutan todos):
//!   • `crear_validador` → devolver un closure con `impl Fn` + `move`
//!   • `unwrap_or_else`  → closures como valores por defecto perezosos
//!   • `repetir`         → `FnMut` (closure que modifica su entorno)
//!   • `aplicar`, `aplicar_dos_veces`, `triple` → closures y funciones como parámetros
//!
//! Ejecutar:  cargo run --example 09_closures
//! Teoría:    capitulos/09-closures.md

fn main() {
    println!("=== 1. Sintaxis ===");
    sintaxis();

    println!("\n=== 2. Closures como parámetros (Fn) ===");
    let extra = 10;
    println!(
        "aplicar(|x| x + extra, 5)      = {}",
        aplicar(|x| x + extra, 5)
    ); // captura `extra`
    println!(
        "aplicar_dos_veces(|x| x*x, 3)  = {}",
        aplicar_dos_veces(|x| x * x, 3)
    );
    println!("aplicar(triple, 4)             = {}", aplicar(triple, 4)); // ¡una fn normal también vale!

    println!("\n=== 3. FnMut: modificar lo capturado ===");
    let mut total = 0;
    repetir(3, || total += 5);
    println!("Total = {total}");

    println!("\n=== 4. FnOnce: consumir lo capturado ===");
    let nombre = String::from("Ferris");
    let despedida = move || nombre; // devuelve (mueve) `nombre` → solo se puede llamar una vez
    println!("{}", ejecutar_una_vez(despedida));
    // despedida();  // ❌ ya se consumió

    println!("\n=== 5. Devolver closures: fábricas ===");
    let contrasena_valida = crear_validador(8);
    let usuario_valido = crear_validador(3);
    println!("contraseña 'ferris'      → {}", contrasena_valida("ferris"));
    println!(
        "contraseña 'cangrejo123' → {}",
        contrasena_valida("cangrejo123")
    );
    println!("usuario 'ana'            → {}", usuario_valido("ana"));

    let mut siguiente_id = contador_desde(100);
    println!(
        "ids: {} {} {}",
        siguiente_id(),
        siguiente_id(),
        siguiente_id()
    );

    println!("\n=== 6. Guardar closures distintos juntos ===");
    // Un alias de tipo hace legible un tipo largo (clippy: type_complexity)
    type Operacion = Box<dyn Fn(i32) -> i32>;
    let operaciones: Vec<(&str, Operacion)> = vec![
        ("doble", Box::new(|x| x * 2)),
        ("cuadrado", Box::new(|x| x * x)),
        ("más extra", Box::new(move |x| x + extra)),
    ];
    for (nombre, op) in &operaciones {
        println!("{nombre}(7) = {}", op(7));
    }

    println!("\n=== 7. Con iteradores (lo más habitual) ===");
    let minimo = 3;
    let largos: Vec<&str> = ["sol", "luna", "mar", "estrella"]
        .into_iter()
        .filter(|p| p.len() > minimo)
        .collect();
    println!("palabras de más de {minimo} letras: {largos:?}");
}

fn sintaxis() {
    // Todas equivalentes:
    fn sumar_uno_fn(x: i32) -> i32 {
        x + 1
    }
    let sumar_uno_v1 = |x: i32| -> i32 { x + 1 };
    let sumar_uno_v2 = |x: i32| x + 1;
    let sumar_uno_v3 = |x| x + 1; // tipo inferido en el primer uso

    println!(
        "{} {} {} {}",
        sumar_uno_fn(1),
        sumar_uno_v1(1),
        sumar_uno_v2(1),
        sumar_uno_v3(1)
    );

    // La diferencia con `fn`: un closure CAPTURA variables de su entorno.
    let saludo = "Hola";
    let saludar = |nombre: &str| format!("{saludo}, {nombre}");
    println!("{}", saludar("Ana"));
}

// ── Los tres traits de closures ──────────────────────────────────────────
//   Fn      → solo LEE lo capturado         → se puede llamar muchas veces
//   FnMut   → MODIFICA lo capturado         → muchas veces, pero necesita `mut`
//   FnOnce  → CONSUME (mueve) lo capturado  → una sola vez
// Jerarquía: todo Fn es FnMut, y todo FnMut es FnOnce.
// Regla práctica al ESCRIBIR una función: pide el trait más permisivo para
// quien llama (FnOnce > FnMut > Fn) que te permita hacer lo que necesitas.

fn aplicar<T>(f: T, valor: i32) -> i32
where
    T: Fn(i32) -> i32,
{
    f(valor)
}

fn aplicar_dos_veces<T>(f: T, valor: i32) -> i32
where
    T: Fn(i32) -> i32,
{
    f(f(valor))
}

fn triple(x: i32) -> i32 {
    x * 3
}

/// `mut accion`: para llamar a un FnMut necesitamos poder mutarlo.
fn repetir(veces: i32, mut accion: impl FnMut()) {
    for _ in 0..veces {
        accion()
    }
}

fn ejecutar_una_vez<F: FnOnce() -> String>(f: F) -> String {
    f()
}

/// Devuelve un closure. `move` es OBLIGATORIO aquí: sin él, el closure
/// tomaría prestado `m`, que muere al terminar la función.
fn crear_validador(m: usize) -> impl Fn(&str) -> bool {
    move |x: &str| x.chars().count() >= m
}

/// Un closure con estado propio (FnMut): cada llamada incrementa su contador.
fn contador_desde(inicio: u32) -> impl FnMut() -> u32 {
    let mut actual = inicio;
    move || {
        let id = actual;
        actual += 1;
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validador_cuenta_caracteres() {
        let v = crear_validador(3);
        assert!(v("año")); // 3 caracteres (4 bytes)
        assert!(!v("ño"));
    }

    #[test]
    fn contador_es_independiente() {
        let mut a = contador_desde(0);
        let mut b = contador_desde(10);
        assert_eq!((a(), a(), b()), (0, 1, 10));
    }

    #[test]
    fn repetir_acumula() {
        let mut n = 0;
        repetir(4, || n += 2);
        assert_eq!(n, 8);
    }
}
