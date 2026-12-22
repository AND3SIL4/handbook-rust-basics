//! # Capítulo 5 — Manejo de errores
//!
//! 📓 De tus notas:
//!   • `basics/src/_main.rs`         → `retirar` + `ErrorRetirada` (variante con datos)
//!   • `basics/src/_errores_main.rs` → `validar` + `ErrorPassword`
//!   • `basics/src/_closures_main.rs`→ `"abc".parse().unwrap_or_else(...)`
//! ➕ Añadido: operador `?`, `From` para convertir errores, `std::error::Error`.
//!
//! Ejecutar:  cargo run --example 05_errores
//! Tests:     cargo test --example 05_errores
//! Teoría:    capitulos/05-errores.md

use std::fmt;
use std::num::ParseIntError;

fn main() {
    println!("=== 1. Errores personalizados: retirar dinero ===");
    for cantidad in [30, 0, 500] {
        match retirar(100, cantidad) {
            Ok(restante) => println!("Quedó después del retiro: {restante}"),
            Err(e) => println!("Error retirando el dinero: {e}"),
        }
    }

    println!("\n=== 2. Validar contraseñas ===");
    for password in ["abc", "rustaceo", "ferris2024", "contraseña"] {
        match validar(password) {
            Ok(()) => println!("{password}: válida"),
            Err(e) => println!("{password}: {e}"),
        }
    }

    println!("\n=== 3. Option / Result: métodos de rescate ===");
    rescates();

    println!("\n=== 4. Operador ? y conversión de errores ===");
    for entrada in ["100 30", "100 x", "100", "10 50"] {
        match procesar_linea(entrada) {
            Ok(r) => println!("'{entrada}' → quedan {r}"),
            Err(e) => println!("'{entrada}' → {e}"),
        }
    }

    println!("\n=== 5. Box<dyn Error>: atajo para prototipos ===");
    if let Err(e) = rapido("7") {
        println!("error: {e}");
    }
    if let Err(e) = rapido("siete") {
        println!("error: {e}");
    }
}

// ── 1. Enum de error con datos ───────────────────────────────────────────

/// Cada forma de fallar es una variante. El que llama puede hacer `match`
/// y reaccionar distinto a cada una (algo imposible con un simple String).
#[derive(Debug, PartialEq)]
enum ErrorRetirada {
    CantidadCero, // (en tus notas: `CandidadCero`, con errata)
    SaldoInsuficiente { saldo: u32, pedido: u32 },
}

/// `Display` define el texto "para humanos" que se imprime con `{}`.
impl fmt::Display for ErrorRetirada {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorRetirada::CantidadCero => write!(f, "No puedes retirar 0"),
            ErrorRetirada::SaldoInsuficiente { saldo, pedido } => {
                write!(f, "Tienes {saldo} y quieres retirar {pedido}")
            }
        }
    }
}

/// Implementar `std::error::Error` (requiere Debug + Display) hace que el tipo
/// encaje con el resto del ecosistema (p. ej. `Box<dyn Error>`).
impl std::error::Error for ErrorRetirada {}

fn retirar(saldo: u32, cantidad: u32) -> Result<u32, ErrorRetirada> {
    if cantidad == 0 {
        return Err(ErrorRetirada::CantidadCero); // salida temprana
    }
    if cantidad > saldo {
        return Err(ErrorRetirada::SaldoInsuficiente {
            saldo,
            pedido: cantidad,
        });
    }
    Ok(saldo - cantidad)
}

// ── 2. Validación ────────────────────────────────────────────────────────

#[derive(Debug, PartialEq)]
enum ErrorPassword {
    Corta,
    SinNumeros,
}

impl fmt::Display for ErrorPassword {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorPassword::Corta => write!(f, "la contraseña es muy corta"),
            ErrorPassword::SinNumeros => write!(f, "la contraseña no contiene números"),
        }
    }
}

/// 💡 Mejora sobre tus notas:
///  - `password.len()` cuenta BYTES. "contraseña" tiene 10 letras pero 11 bytes
///    (la `ñ` ocupa 2). Con `chars().count()` contamos caracteres reales.
///  - `contiene_numeros` con un bucle manual se puede expresar con `any`.
fn validar(password: &str) -> Result<(), ErrorPassword> {
    if password.chars().count() < 8 {
        return Err(ErrorPassword::Corta);
    }
    // .any() se detiene en el primer dígito que encuentra
    if !password.chars().any(|c| c.is_ascii_digit()) {
        return Err(ErrorPassword::SinNumeros);
    }
    Ok(())
}

// ── 3. Métodos de Option y Result ────────────────────────────────────────

// Clippy marcaría dos cosas aquí, que dejamos a propósito por ser didácticas:
//  - `unwrap_or_else(|_| 0)`: con un valor constante basta `unwrap_or(0)`
//    (el closure solo compensa si calcular el valor por defecto es costoso).
//  - `unwrap_or_else` sobre un `None` literal: en código real el Option vendría de fuera.
#[allow(
    clippy::unnecessary_lazy_evaluations,
    clippy::unnecessary_literal_unwrap
)]
fn rescates() {
    // unwrap_or_else: valor por defecto calculado de forma perezosa
    // 📓 De tus notas (_closures_main.rs)
    let configurado: Option<u32> = None;
    let puerto = configurado.unwrap_or_else(|| {
        println!("  usando puerto por defecto");
        8000
    });
    println!("puerto = {puerto}");

    let numero = "abc".parse::<i32>().unwrap_or_else(|_| 0);
    println!("'abc' como número (o 0) = {numero}");

    // Otros muy usados:
    let r: Result<i32, String> = Err("falló".into());
    println!("unwrap_or(-1)      = {}", r.clone().unwrap_or(-1));
    println!("unwrap_or_default  = {}", r.clone().unwrap_or_default());
    println!("is_err             = {}", r.is_err());
    println!("ok() → Option      = {:?}", r.ok());
    println!(
        "map                = {:?}",
        "21".parse::<i32>().map(|n| n * 2)
    );
    println!("ok_or (Option→Result) = {:?}", None::<i32>.ok_or("vacío"));

    // unwrap() / expect(): entran en PÁNICO si hay error.
    // Úsalos solo en prototipos, tests o cuando sea imposible que falle.
    let seguro: i32 = "5".parse().expect("un literal válido siempre parsea");
    println!("expect = {seguro}");
}

// ── 4. El operador ? ─────────────────────────────────────────────────────

/// Error de "aplicación" que agrupa los errores de las capas inferiores.
#[derive(Debug)]
enum ErrorApp {
    Formato(String),
    NumeroInvalido(ParseIntError),
    Retirada(ErrorRetirada),
}

impl fmt::Display for ErrorApp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorApp::Formato(m) => write!(f, "formato inválido: {m}"),
            ErrorApp::NumeroInvalido(e) => write!(f, "número inválido: {e}"),
            ErrorApp::Retirada(e) => write!(f, "retirada rechazada: {e}"),
        }
    }
}

// `?` llama a `From::from` sobre el error automáticamente.
// Implementando From, `?` convierte ParseIntError → ErrorApp sin código extra.
impl From<ParseIntError> for ErrorApp {
    fn from(e: ParseIntError) -> Self {
        ErrorApp::NumeroInvalido(e)
    }
}

impl From<ErrorRetirada> for ErrorApp {
    fn from(e: ErrorRetirada) -> Self {
        ErrorApp::Retirada(e)
    }
}

/// Lee "saldo cantidad" y retira. Cada `?` significa:
/// "si es Ok, dame el valor; si es Err, devuélvelo YA (convertido) al que me llamó".
fn procesar_linea(linea: &str) -> Result<u32, ErrorApp> {
    let mut partes = linea.split_whitespace();
    let saldo = partes
        .next()
        .ok_or_else(|| ErrorApp::Formato("falta el saldo".into()))?;
    let cantidad = partes
        .next()
        .ok_or_else(|| ErrorApp::Formato("falta la cantidad".into()))?;

    let saldo: u32 = saldo.parse()?; // ParseIntError → ErrorApp
    let cantidad: u32 = cantidad.parse()?;
    let restante = retirar(saldo, cantidad)?; // ErrorRetirada → ErrorApp
    Ok(restante)
}

/// `Box<dyn Error>` acepta cualquier error: cómodo, pero el que llama ya no
/// puede hacer `match` sobre variantes concretas.
fn rapido(texto: &str) -> Result<i32, Box<dyn std::error::Error>> {
    let n: i32 = texto.parse()?;
    println!("rápido: {texto} → {n}");
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retirar_ok() {
        assert_eq!(retirar(100, 30), Ok(70));
    }

    #[test]
    fn retirar_cero() {
        assert_eq!(retirar(100, 0), Err(ErrorRetirada::CantidadCero));
    }

    #[test]
    fn retirar_insuficiente() {
        assert_eq!(
            retirar(10, 50),
            Err(ErrorRetirada::SaldoInsuficiente {
                saldo: 10,
                pedido: 50
            })
        );
    }

    #[test]
    fn password_con_enie_cuenta_caracteres() {
        // 7 caracteres pero 8 bytes: con len() pasaría por error.
        assert_eq!(validar("año1234"), Err(ErrorPassword::Corta));
    }

    #[test]
    fn password_valida() {
        assert!(validar("ferris2024").is_ok());
    }

    #[test]
    fn interrogacion_propaga() {
        assert!(matches!(
            procesar_linea("1 x"),
            Err(ErrorApp::NumeroInvalido(_))
        ));
        assert!(matches!(procesar_linea("1"), Err(ErrorApp::Formato(_))));
        assert_eq!(procesar_linea("9 4").unwrap(), 5);
    }
}
