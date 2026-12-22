//! # Capítulo 6 — Genéricos
//!
//! 📓 De tus notas: `basics/src/_generics_main.rs`
//!   • `mayor<T: PartialOrd>`
//!   • `Punto<T>` y `Punto<T, U>` con `intercambiar`
//!   ⚠️ En el original faltaba un `;` en `let another = q.intercambiar()` y,
//!      además, `q` ya se había movido. Aquí está corregido y explicado.
//!
//! Ejecutar:  cargo run --example 06_genericos
//! Teoría:    capitulos/06-genericos.md

use std::fmt::Display;

fn main() {
    println!("=== 1. Funciones genéricas con trait bounds ===");
    println!("{}", mayor(&[34, 50, 25, 100, 65]));
    println!("{}", mayor(&['y', 'm', 'a', 'q']));
    println!("{}", mayor(&[1.5, 0.3, 2.7]));
    println!("{}", mayor(&["pera", "manzana", "uva"])); // orden alfabético
    // mayor::<i32>(&[]);  // 💥 entraría en pánico: lista[0] no existe
    println!("mayor_seguro(&[]) = {:?}", mayor_seguro::<i32>(&[]));

    println!("\n=== 2. Struct genérico con UN tipo ===");
    let nombres = PuntoIgual {
        x: "Andres",
        y: "Felipe",
    };
    println!("x = {}, y = {}", nombres.x, nombres.y);
    // let mal = PuntoIgual { x: 5, y: 4.0 };  // ❌ x e y deben ser del MISMO T

    println!("\n=== 3. Struct genérico con DOS tipos ===");
    let p = Punto { x: 5, y: 'a' };
    let q = p.intercambiar(); // `p` se MUEVE (intercambiar toma `self`)
    println!("q: x = {}, y = {}", q.x, q.y);
    let r = q.intercambiar(); // `q` también se mueve; usamos `r` a partir de aquí
    println!("r: x = {}, y = {}", r.x, r.y);

    println!("\n=== 4. impl solo para tipos concretos ===");
    let f = Punto {
        x: 3.0_f64,
        y: 4.0_f64,
    };
    println!("distancia al origen = {}", f.distancia_al_origen());
    // Punto { x: 1, y: 'a' }.distancia_al_origen(); // ❌ solo existe para Punto<f64, f64>

    println!("\n=== 5. Varias restricciones y `where` ===");
    mostrar_par(&"edad", &30);
    println!("{}", resumen(&[3, 9, 1]));

    println!("\n=== 6. Enums genéricos de la librería estándar ===");
    // Option<T> y Result<T, E> son genéricos: no son "magia", son enums normales.
    let a: Option<i32> = Some(3);
    let b: Result<&str, String> = Ok("bien");
    println!("{a:?} {b:?}");
}

/// `T: PartialOrd` = "cualquier tipo T que se pueda comparar con `>`".
/// Sin esa restricción, el compilador no sabría si `elemento > mayor` tiene sentido.
/// Devolvemos `&T` para no exigir `Copy` ni `Clone`.
fn mayor<T: PartialOrd>(lista: &[T]) -> &T {
    let mut mayor = &lista[0];
    for elemento in lista {
        if elemento > mayor {
            mayor = elemento;
        }
    }
    mayor
}

/// Versión que no entra en pánico con listas vacías.
fn mayor_seguro<T: PartialOrd>(lista: &[T]) -> Option<&T> {
    let mut iter = lista.iter();
    let mut mayor = iter.next()?; // `?` también funciona con Option
    for e in iter {
        if e > mayor {
            mayor = e;
        }
    }
    Some(mayor)
}

struct PuntoIgual<T> {
    x: T,
    y: T,
}

/// Permite que x e y sean de tipos distintos.
#[derive(Debug)]
struct Punto<T, U> {
    x: T,
    y: U,
}

impl<T, U> Punto<T, U> {
    /// Devuelve un punto nuevo con x e y intercambiados.
    /// Toma `self` por valor: consume el punto original y mueve sus campos
    /// al nuevo, sin copiar ni clonar nada.
    fn intercambiar(self) -> Punto<U, T> {
        Punto {
            x: self.y,
            y: self.x,
        }
    }
}

/// Bloque `impl` que solo aplica cuando T y U son `f64`.
impl Punto<f64, f64> {
    fn distancia_al_origen(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

/// Varias restricciones con `+`.
fn mostrar_par<A: Display, B: Display + PartialOrd>(clave: &A, valor: &B) {
    println!("{clave} = {valor}");
}

/// La cláusula `where` es lo mismo, pero más legible cuando hay muchas.
fn resumen<T>(lista: &[T]) -> String
where
    T: Display + PartialOrd,
{
    format!("{} elementos, el mayor es {}", lista.len(), mayor(lista))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mayor_de_strings() {
        assert_eq!(*mayor(&["b", "c", "a"]), "c");
    }

    #[test]
    fn mayor_seguro_vacio() {
        let vacio: [u8; 0] = [];
        assert_eq!(mayor_seguro(&vacio), None);
    }

    #[test]
    fn intercambiar_dos_veces_vuelve_al_original() {
        let p = Punto { x: 1, y: "uno" }.intercambiar().intercambiar();
        assert_eq!((p.x, p.y), (1, "uno"));
    }
}
