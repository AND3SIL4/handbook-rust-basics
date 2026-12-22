# 0 · Cómo usar este manual

[Índice](../README.md) · Siguiente → [1 · Fundamentos](01-fundamentos.md)

## La idea

Cada capítulo tiene **dos mitades**:

| Mitad | Dónde | Para qué |
|---|---|---|
| Teoría | `capitulos/NN-tema.md` | Leer: conceptos, reglas, errores típicos, ejercicios |
| Práctica | `examples/NN_tema.rs` | Ejecutar, romper y modificar: código comentado línea a línea + tests |

Lee el capítulo con el ejemplo abierto al lado. Cuando el texto diga
"descomenta la línea ❌", hazlo: **leer los errores del compilador es la mitad
del aprendizaje en Rust**.

## Marcas que verás

| Marca | Significado |
|---|---|
| 📓 | Viene de tus notas originales (`basics/`, `mi_app/`) |
| ➕ | Material añadido para completar el tema |
| ❌ | Código que **no compila** (comentado a propósito) |
| 💥 | Código que compila pero **entra en pánico** al ejecutar |
| 💡 | Mejora o consejo sobre el código original |
| ⚠️ | Trampa habitual |

## Comandos

```bash
# Ejecutar el ejemplo de un capítulo
cargo run --example 05_errores

# Ejecutar los tests de un ejemplo
cargo test --example 05_errores

# Todo: librería, ejemplos, doc tests y el crate `utilidades`
cargo test --workspace --all-targets
cargo test --workspace --doc

# Ver println! dentro de los tests
cargo test --example 14_testing -- --nocapture

# Documentación HTML de la librería del manual
cargo doc --open

# Herramientas que conviene usar SIEMPRE
cargo fmt        # formatea el código
cargo clippy     # linter: sugiere código más idiomático
cargo check      # compila sin generar binario (más rápido)
```

## ¿Por qué `examples/`?

En tus notas originales cada tema estaba en un archivo `_tema_main.rs` y las
variantes se dejaban **comentadas**, porque un paquete solo puede tener un
`main`. Cargo trata cada archivo de `examples/` como un programa independiente
con su propio `main`, así que aquí **todas las variantes se ejecutan** y además
se pueden testear.

## Estructura del proyecto

```text
manual-rust/
├── Cargo.toml              ← paquete + raíz del workspace
├── README.md               ← índice del manual
├── capitulos/              ← teoría (este directorio)
├── apendices/              ← chuleta, errores del compilador, glosario, mapa de notas
├── examples/               ← un programa ejecutable por capítulo
├── src/                    ← librería `manual_rust` (módulos, doc tests)
│   ├── lib.rs
│   ├── calculadora.rs
│   ├── porcentaje.rs
│   ├── tienda.rs
│   └── tienda/{avisos,carrito}.rs
└── utilidades/             ← segundo crate del workspace
```

## Ruta sugerida

1. **Base (1 – 4):** sin esto no se entiende nada más. Dedica tiempo extra al capítulo 2 (ownership).
2. **Rust idiomático (5 – 10):** errores, genéricos, traits, lifetimes, closures, iteradores.
3. **Avanzado (11 – 12):** smart pointers y concurrencia.
4. **Proyecto real (13 – 14):** organizar código y testearlo.

Al terminar cada capítulo, haz al menos **un ejercicio** de su sección final.
