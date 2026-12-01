# Gestor de tareas en Rust

`tareas` es una lista de tareas para la terminal, hecha en Rust como ejemplo de introducción al lenguaje. Se maneja con cuatro comandos, `add`, `list`, `done` y `remove`, y guarda las tareas en un archivo JSON para que sigan ahí la próxima vez que lo ejecutes.

Usa Rust 1.100 con la edición 2024, y dos tipos de librerías: [clap](https://crates.io/crates/clap) para los argumentos de la línea de comandos y [serde](https://crates.io/crates/serde) con [serde_json](https://crates.io/crates/serde_json) para leer y escribir el JSON. Para no explicar cada concepto de golpe, el código es deliberadamente pequeño.

El tutorial completo, paso a paso, está en Neoguias: [Tutorial de introducción a Rust](https://www.neoguias.com/tutorial-rust/).

## Cómo arrancarlo

```bash
cargo run -- add "Comprar pan"
cargo run -- list
cargo run -- done 1
cargo run -- remove 1
```

Las tareas se guardan en `tareas.json`, en la carpeta desde la que ejecutes el programa. Si defines la variable de entorno `TAREAS_FILE`, se usa ese archivo en su lugar.

Para compilar la versión optimizada y usar el binario directamente:

```bash
cargo build --release
./target/release/tareas list
```

Si no tienes Rust instalado, puedes usar la imagen oficial de Docker:

```bash
docker run --rm -it -v "$PWD":/workspace -w /workspace --user "$(id -u):$(id -g)" -e CARGO_HOME=/tmp/cargo -e HOME=/tmp rust:1.100 cargo run -- list
```

Las pruebas se ejecutan con:

```bash
cargo test
```

Probado con Rust 1.100.

## Dónde está cada cosa

- [`src/main.rs`](src/main.rs): la línea de comandos, definida con clap, y la función `run`, que carga la lista, ejecuta el comando y la guarda.
- [`src/task.rs`](src/task.rs): la tarea y las operaciones de añadir, completar y borrar, con sus pruebas.
- [`src/storage.rs`](src/storage.rs): la lectura y escritura del archivo JSON, con sus pruebas.
- [`src/error.rs`](src/error.rs): el tipo de error del programa, con un texto en español para cada caso.
- [`Cargo.toml`](Cargo.toml): las dependencias y el perfil `release`, que elimina los símbolos para reducir el tamaño del binario.

## Autor

Creado por [Edu Lázaro](https://edulazaro.com) para [Neoguias](https://www.neoguias.com).

## Licencia

Este ejemplo es software libre con [licencia MIT](LICENSE).
