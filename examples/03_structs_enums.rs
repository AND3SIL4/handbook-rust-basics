//! # Capítulo 3 — Structs, enums y pattern matching
//!
//! ➕ Material base añadido + 📓 de tus notas: el *newtype* `Porcentaje`
//! (`basics/src/main.rs`) y el struct unitario `Ferris` (`mi_app/src/main.rs`).
//!
//! Ejecutar:  cargo run --example 03_structs_enums
//! Teoría:    capitulos/03-structs-enums.md

use manual_rust::porcentaje::Porcentaje;

// ── Structs ──────────────────────────────────────────────────────────────

/// Struct con campos con nombre. `#[derive(...)]` genera implementaciones
/// automáticas de traits: Debug ({:?}), Clone (.clone()), PartialEq (==).
#[derive(Debug, Clone, PartialEq)]
struct Usuario {
    nombre: String,
    email: String,
    activo: bool,
}

impl Usuario {
    /// Función asociada (sin `self`): se llama con `Usuario::new(...)`.
    /// Por convención, `new` es el "constructor".
    fn new(nombre: &str, email: &str) -> Self {
        Self {
            nombre: nombre.to_string(),
            email: email.to_string(),
            activo: true,
        }
    }

    /// Método que solo LEE: `&self`
    fn saludo(&self) -> String {
        format!("Hola, {} <{}>", self.nombre, self.email)
    }

    /// Método que MODIFICA: `&mut self`
    fn desactivar(&mut self) {
        self.activo = false;
    }

    /// Método que CONSUME el valor: `self` (después ya no se puede usar)
    fn into_nombre(self) -> String {
        self.nombre
    }
}

/// *Tuple struct*: campos sin nombre.
struct Color(u8, u8, u8);

/// *Unit struct*: sin campos. Útil para implementar traits (ver capítulo 7).
/// 📓 De tus notas: `struct Ferris;` en mi_app.
struct Ferris;

impl Ferris {
    fn presentarse(&self) -> &'static str {
        "Soy Ferris 🦀"
    }
}

// ── Enums ────────────────────────────────────────────────────────────────

/// Cada variante puede llevar datos distintos.
#[derive(Debug)]
enum Mensaje {
    Salir,                    // sin datos
    Mover { x: i32, y: i32 }, // como un struct
    Escribir(String),         // como una tupla
    CambiarColor(u8, u8, u8),
}

impl Mensaje {
    fn describir(&self) -> String {
        // `match` es EXHAUSTIVO: si añades una variante, el compilador te avisa
        // de todos los match que no la cubren. Es una de las grandes ventajas.
        match self {
            Mensaje::Salir => "salir".to_string(),
            Mensaje::Mover { x, y } => format!("mover a ({x}, {y})"),
            Mensaje::Escribir(texto) => format!("escribir '{texto}'"),
            Mensaje::CambiarColor(r, g, b) => format!("color #{r:02x}{g:02x}{b:02x}"),
        }
    }
}

fn main() {
    println!("=== 1. Structs y métodos ===");
    let mut ana = Usuario::new("Ana", "ana@ejemplo.com");
    println!("{}", ana.saludo());
    ana.desactivar();
    println!("{ana:?}");

    // Sintaxis de actualización: copia el resto de campos de otro valor
    let luis = Usuario {
        nombre: String::from("Luis"),
        ..ana.clone()
    };
    println!("{luis:#?}");
    println!("¿ana == luis? {}", ana == luis);
    let nombre = ana.into_nombre(); // `ana` se mueve aquí
    println!("nombre extraído: {nombre}");

    let negro = Color(0, 0, 0);
    println!("negro = ({}, {}, {})", negro.0, negro.1, negro.2);
    println!("{}", Ferris.presentarse());

    println!("\n=== 2. Newtype con validación (Porcentaje) ===");
    let descuento = Porcentaje::new(20);
    println!("20% de 50 = {}", descuento.de(50.0));
    match Porcentaje::try_new(120) {
        Ok(p) => println!("válido: {p:?}"),
        Err(e) => println!("inválido: {e}"),
    }

    println!("\n=== 3. Enums y match ===");
    let mensajes = [
        Mensaje::Mover { x: 3, y: -1 },
        Mensaje::Escribir(String::from("hola")),
        Mensaje::CambiarColor(255, 128, 0),
        Mensaje::Salir,
    ];
    for m in &mensajes {
        println!("{m:?} → {}", m.describir());
    }

    println!("\n=== 4. Option<T>: Rust no tiene null ===");
    option_basico();

    println!("\n=== 5. Patrones avanzados ===");
    patrones();
}

fn option_basico() {
    // enum Option<T> { Some(T), None }  — viene en el prelude
    let numeros = [4, 8, 15];
    let encontrado: Option<&i32> = numeros.iter().find(|&&n| n > 5);
    let no_encontrado = numeros.iter().find(|&&n| n > 100);

    match encontrado {
        Some(n) => println!("primero > 5: {n}"),
        None => println!("ninguno"),
    }

    // `if let`: cuando solo te interesa UN caso
    if let Some(n) = no_encontrado {
        println!("encontré {n}");
    } else {
        println!("nada mayor que 100");
    }

    // `let ... else`: extrae o sale temprano
    let Some(primero) = numeros.first() else {
        println!("lista vacía");
        return;
    };
    println!("primero = {primero}");

    // Métodos útiles (ver también capítulo 5)
    println!("unwrap_or: {}", no_encontrado.unwrap_or(&0));
    println!("map: {:?}", encontrado.map(|n| n * 2));
}

fn patrones() {
    let punto = (3, -3);
    match punto {
        (0, 0) => println!("origen"),
        (x, 0) | (0, x) => println!("sobre un eje, a {x}"),
        (x, y) if x == -y => println!("en la diagonal inversa ({x}, {y})"), // guarda
        (x, y) => println!("en ({x}, {y})"),
    }

    let edad = 42;
    match edad {
        n @ 0..=17 => println!("{n}: menor"), // `@` liga el valor a un nombre
        n => println!("{n}: adulto"),
    }

    // Desestructurar structs
    let u = Usuario::new("Eva", "eva@ejemplo.com");
    let Usuario { nombre, activo, .. } = u;
    println!("{nombre} activo={activo}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describir_mover() {
        assert_eq!(Mensaje::Mover { x: 1, y: 2 }.describir(), "mover a (1, 2)");
    }

    #[test]
    fn color_hex() {
        assert_eq!(
            Mensaje::CambiarColor(255, 0, 16).describir(),
            "color #ff0010"
        );
    }
}
