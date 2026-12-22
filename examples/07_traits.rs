//! # Capítulo 7 — Traits
//!
//! 📓 De tus notas:
//!   • `basics/src/_traits_main.rs` → trait `Forma`, `Box<dyn Forma>`, `area_total`
//!   • `mi_app/src/main.rs`         → trait `Saludo` con método por defecto
//!   • `basics/src/_crates_main.rs` → `impl fmt::Display for Extracto`
//! ➕ Añadido: genéricos vs `dyn` (estático vs dinámico), traits derivables,
//!    sobrecarga de operadores.
//!
//! Ejecutar:  cargo run --example 07_traits
//! Teoría:    capitulos/07-traits.md

use std::fmt;
use std::ops::Add;

// ── 1. Definir e implementar un trait ────────────────────────────────────

/// Un trait es un *contrato*: "todo tipo que sea Forma sabe dar su área y nombre".
trait Forma {
    fn area(&self) -> f64;
    fn nombre(&self) -> String;

    /// Método con implementación POR DEFECTO, construido sobre los otros.
    /// Los tipos lo heredan gratis, pero pueden sobrescribirlo.
    fn describir(&self) -> String {
        format!("{}: {:.2}", self.nombre(), self.area())
    }
}

struct Rectangulo {
    ancho: f64,
    alto: f64,
}

struct Circulo {
    radio: f64,
}

impl Forma for Rectangulo {
    fn area(&self) -> f64 {
        self.ancho * self.alto
    }
    fn nombre(&self) -> String {
        String::from("Rectángulo")
    }
}

impl Forma for Circulo {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radio * self.radio
    }
    fn nombre(&self) -> String {
        String::from("Círculo")
    }
    // Sobrescribimos el método por defecto
    fn describir(&self) -> String {
        format!("Círculo de radio {} (área {:.2})", self.radio, self.area())
    }
}

// ── 2. Despacho dinámico: Box<dyn Trait> ─────────────────────────────────

/// Suma el área de todas las formas.
/// `&[Box<dyn Forma>]` = slice de cajas que contienen "algo que es Forma",
/// cada una puede ser de un tipo DISTINTO. El método a llamar se decide en
/// tiempo de ejecución (vtable).
fn area_total(formas: &[Box<dyn Forma>]) -> f64 {
    // Tu versión usaba un bucle con acumulador; con iteradores:
    formas.iter().map(|f| f.area()).sum()
}

// ── 3. Despacho estático: genéricos / impl Trait ─────────────────────────

/// Con genéricos, el compilador crea una copia de la función por cada tipo
/// concreto (monomorfización): más rápido, pero todos los elementos de una
/// lista tendrían que ser del MISMO tipo.
fn imprimir_forma(f: &impl Forma) {
    println!("  [estático] {}", f.describir());
}

/// Equivalente a lo anterior con sintaxis explícita:
fn doble_area<T: Forma>(f: &T) -> f64 {
    f.area() * 2.0
}

// ── 4. Trait con implementación por defecto (mi_app) ─────────────────────

trait Saludo {
    fn hola(&self) -> String {
        String::from("hola")
    }
}

struct Ferris;
impl Saludo for Ferris {} // sin cuerpo: usa la implementación por defecto

struct Robot;
impl Saludo for Robot {
    fn hola(&self) -> String {
        String::from("BEEP. HOLA, HUMANO.")
    }
}

// ── 5. Implementar traits de la librería estándar ────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Vector2 {
    x: f64,
    y: f64,
}

/// Display → cómo se muestra con `{}`
impl fmt::Display for Vector2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "⟨{}, {}⟩", self.x, self.y)
    }
}

/// Add → permite usar el operador `+`
impl Add for Vector2 {
    type Output = Vector2;
    fn add(self, otro: Vector2) -> Vector2 {
        Vector2 {
            x: self.x + otro.x,
            y: self.y + otro.y,
        }
    }
}

/// From → conversión desde otro tipo (y gratis: `.into()`)
impl From<(f64, f64)> for Vector2 {
    fn from((x, y): (f64, f64)) -> Self {
        Vector2 { x, y }
    }
}

fn main() {
    println!("=== 1 y 2. Formas con dyn ===");
    let formas: Vec<Box<dyn Forma>> = vec![
        Box::new(Rectangulo {
            ancho: 2.0,
            alto: 3.0,
        }),
        Box::new(Circulo { radio: 1.0 }),
        Box::new(Circulo { radio: 0.5 }),
    ];
    for forma in &formas {
        println!("{}", forma.describir());
    }
    println!("Total: {:.2}", area_total(&formas));

    println!("\n=== 3. Despacho estático ===");
    let r = Rectangulo {
        ancho: 1.0,
        alto: 4.0,
    };
    imprimir_forma(&r);
    println!("  doble área = {}", doble_area(&r));

    println!("\n=== 4. Métodos por defecto ===");
    println!("Ferris dice: {}", Ferris.hola());
    println!("Robot dice:  {}", Robot.hola());
    let saludadores: [&dyn Saludo; 2] = [&Ferris, &Robot];
    for s in saludadores {
        println!("  {}", s.hola());
    }

    println!("\n=== 5. Traits estándar ===");
    let a = Vector2 { x: 1.0, y: 2.0 };
    let b: Vector2 = (0.5, 0.5).into(); // gracias a From
    let c = a + b; // gracias a Add (y Copy: `a` y `b` siguen siendo usables)
    println!("{a} + {b} = {c}");
    println!("Debug: {c:?}");
    println!("Default: {}", Vector2::default());
    println!("¿a == b? {}", a == b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area_total_suma() {
        let formas: Vec<Box<dyn Forma>> = vec![
            Box::new(Rectangulo {
                ancho: 2.0,
                alto: 3.0,
            }),
            Box::new(Rectangulo {
                ancho: 1.0,
                alto: 1.0,
            }),
        ];
        assert_eq!(area_total(&formas), 7.0);
    }

    #[test]
    fn saludo_por_defecto() {
        assert_eq!(Ferris.hola(), "hola");
    }

    #[test]
    fn suma_vectores() {
        let v = Vector2::from((1.0, 1.0)) + Vector2::from((2.0, 3.0));
        assert_eq!(v, Vector2 { x: 3.0, y: 4.0 });
    }
}
