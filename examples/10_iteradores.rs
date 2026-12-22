//! # Capítulo 10 — Iteradores
//!
//! 📓 De tus notas: `basics/src/_iterators_main.rs`
//!   • `Fibonacci` (iterador infinito) con `take`, `filter`, `sum`
//!   • `Contador` (iterador finito): "Build my own iterator and gain all the
//!     special methods" — implementas solo `next` y obtienes +70 métodos gratis.
//! ➕ Añadido: iter / iter_mut / into_iter, catálogo de adaptadores y consumidores.
//!
//! Ejecutar:  cargo run --example 10_iteradores
//! Teoría:    capitulos/10-iteradores.md

fn main() {
    println!("=== 1. Iteradores propios ===");
    let primeros: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("Fibonacci: {primeros:?}");

    let suma_pares: u64 = Fibonacci::new().take(20).filter(|n| n % 2 == 0).sum();
    println!("Suma de los pares (primeros 20): {suma_pares}");

    let total: u32 = Contador::new(3).sum();
    println!("Contador::new(3).sum() = {total}");

    // Combinando dos iteradores propios
    let pares: Vec<(u32, u64)> = Contador::new(5).zip(Fibonacci::new().skip(1)).collect();
    println!("zip: {pares:?}");

    println!("\n=== 2. iter vs iter_mut vs into_iter ===");
    tres_formas();

    println!("\n=== 3. Adaptadores (perezosos) ===");
    adaptadores();

    println!("\n=== 4. Consumidores ===");
    consumidores();

    println!("\n=== 5. Pereza: nada pasa hasta consumir ===");
    let iter = [1, 2, 3].iter().map(|x| {
        println!("  procesando {x}");
        x * 10
    });
    println!("(iterador creado, aún no se ha procesado nada)");
    let v: Vec<i32> = iter.collect();
    println!("resultado {v:?}");
}

// ── Iterador infinito ────────────────────────────────────────────────────

struct Fibonacci {
    a: u64,
    b: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { a: 0, b: 1 }
    }
}

impl Iterator for Fibonacci {
    /// *Tipo asociado*: qué produce el iterador.
    type Item = u64;

    /// Nunca devuelve `None` → infinito. Siempre hay que limitarlo (`take`,
    /// `take_while`…) antes de consumirlo, o el programa no termina.
    fn next(&mut self) -> Option<Self::Item> {
        let actual = self.a;
        self.a = self.b;
        self.b += actual;
        Some(actual)
    }
}

// ── Iterador finito ──────────────────────────────────────────────────────

struct Contador {
    actual: u32,
    limite: u32,
}

impl Contador {
    fn new(limite: u32) -> Self {
        Contador { actual: 0, limite }
    }
}

impl Iterator for Contador {
    type Item = u32;

    /// Devuelve `None` al llegar al límite: así indica "se acabó".
    fn next(&mut self) -> Option<Self::Item> {
        if self.actual < self.limite {
            self.actual += 1;
            Some(self.actual)
        } else {
            None
        }
    }
}

fn tres_formas() {
    let mut nombres = vec![String::from("ana"), String::from("luis")];

    // iter()      → presta: produce &T
    for n in nombres.iter() {
        print!("{n} ");
    }
    println!("(iter)");

    // iter_mut()  → presta mutable: produce &mut T
    for n in nombres.iter_mut() {
        n.push('!');
    }
    println!("{nombres:?} (iter_mut)");

    // into_iter() → consume: produce T. `nombres` deja de existir.
    let mayus: Vec<String> = nombres.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{mayus:?} (into_iter)");
    // `for x in &v` ≡ v.iter(),  `for x in &mut v` ≡ v.iter_mut(),  `for x in v` ≡ v.into_iter()
}

fn adaptadores() {
    let nums = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let r: Vec<i32> = nums.iter().map(|x| x * x).collect();
    println!("map         {r:?}");
    let r: Vec<&i32> = nums.iter().filter(|&&x| x % 3 == 0).collect();
    println!("filter      {r:?}");
    let r: Vec<i32> = ["1", "x", "3"]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    println!("filter_map  {r:?}");
    let r: Vec<(usize, char)> = "abc".chars().enumerate().collect();
    println!("enumerate   {r:?}");
    let r: Vec<&i32> = nums.iter().skip(2).step_by(3).collect();
    println!("skip+step   {r:?}");
    let r: Vec<&i32> = nums.iter().take_while(|&&x| x < 4).collect();
    println!("take_while  {r:?}");
    let r: Vec<i32> = nums.iter().rev().take(3).copied().collect();
    println!("rev+take    {r:?}");
    let r: Vec<i32> = [1, 2].iter().chain([9].iter()).copied().collect();
    println!("chain       {r:?}");
    let r: Vec<char> = ["ab", "cd"].iter().flat_map(|s| s.chars()).collect();
    println!("flat_map    {r:?}");
    let r: Vec<Vec<i32>> = nums.chunks(4).map(|c| c.to_vec()).collect();
    println!("chunks      {r:?}");
    let r: Vec<i32> = nums.windows(2).map(|w| w[1] - w[0]).collect();
    println!("windows     {r:?}");
}

fn consumidores() {
    let nums = [4, 8, 15, 16, 23, 42];

    println!("sum         {}", nums.iter().sum::<i32>());
    println!("product     {}", [1, 2, 3, 4].iter().product::<i32>());
    println!("count       {}", nums.iter().filter(|&&x| x > 10).count());
    println!(
        "min / max   {:?} / {:?}",
        nums.iter().min(),
        nums.iter().max()
    );
    println!("find        {:?}", nums.iter().find(|&&x| x > 15));
    println!("position    {:?}", nums.iter().position(|&x| x == 23));
    println!(
        "any / all   {} / {}",
        nums.iter().any(|&x| x > 40),
        nums.iter().all(|&x| x > 0)
    );
    println!(
        "fold        {}",
        nums.iter()
            .fold(String::new(), |acc, x| acc + &x.to_string())
    );
    println!("last        {:?}", nums.iter().last());
    println!(
        "max_by_key  {:?}",
        ["sol", "estrella", "mar"].iter().max_by_key(|s| s.len())
    );

    // collect puede construir muchas colecciones distintas: el tipo lo decide
    let texto: String = vec!['h', 'o', 'l', 'a'].into_iter().collect();
    println!("collect→String {texto}");
    let (pares, impares): (Vec<i32>, Vec<i32>) = nums.iter().partition(|&&x| x % 2 == 0);
    println!("partition   {pares:?} {impares:?}");
    // Vec<Result<T,E>> → Result<Vec<T>,E>: se detiene en el primer error
    let todos: Result<Vec<i32>, _> = ["1", "2", "tres"]
        .iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("collect→Result {todos:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fibonacci_primeros() {
        let v: Vec<u64> = Fibonacci::new().take(7).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8]);
    }

    #[test]
    fn contador_termina() {
        let mut c = Contador::new(2);
        assert_eq!(c.next(), Some(1));
        assert_eq!(c.next(), Some(2));
        assert_eq!(c.next(), None);
    }

    #[test]
    fn suma_pares_fibonacci() {
        let s: u64 = Fibonacci::new().take(20).filter(|n| n % 2 == 0).sum();
        assert_eq!(s, 3382);
    }
}
