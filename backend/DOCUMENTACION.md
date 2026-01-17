# Documentación del Proyecto: shuttleSim_backend

## Descripción General

`shuttleSim_backend` es una aplicación de backend desarrollada en Rust que simula la operativa de un almacén automatizado mediante robots tipo shuttle.

La simulación se compone de:

- **Almacén (Warehouse):** Representado por una serie de filas, donde opera un shuttle en cada una.
- **Shuttles:** Robots que se mueven por las filas del almacén. Cada shuttle es controlado de forma independiente.
- **Servidores:** La aplicación levanta dos tipos de servidores para interactuar con la simulación:
    - **Servidor HTTP:** Proporciona una vista general del estado del almacén.
    - **Servidor Modbus TCP:** Permite la comunicación y control individual de cada shuttle.

## Estructura del Proyecto

El proyecto sigue una estructura modular para separar las distintas responsabilidades de la aplicación:

```
/
├── Cargo.toml
├── src/
│   ├── main.rs
│   └── modules/
│       ├── domain/
│       │   ├── shuttle/
│       │   └── warehouse/
│       ├── servers/
│       │   ├── http.rs
│       │   └── modbus.rs
│       ├── services/
│       │   └── autosat/
│       └── utils/
└── Dockerfile
```

### Componentes Principales

- **`main.rs`:** Es el punto de entrada de la aplicación. Se encarga de:
    1. Inicializar la simulación: crea los shuttles y el almacén.
    2. Instanciar y configurar los servidores HTTP y Modbus.
    3. Lanzar los servidores de forma asíncrona.

- **`modules/domain/`:** Contiene la lógica de negocio y las estructuras de datos principales.
    - **`shuttle.rs`:** Define la estructura `Shuttle`, que representa un robot, su estado y sus registros.
    - **`warehouse.rs`:** Define las estructuras `Warehouse` y `WarehouseRow`, que modelan el almacén y sus filas.

- **`modules/servers/`:** Implementa los servidores que exponen la funcionalidad de la simulación.
    - **`http.rs`:** Implementa el servidor HTTP utilizando la librería `warp`. Expone un endpoint `GET` que devuelve el estado actual de todas las filas del almacén en formato JSON.
    - **`modbus.rs`:** Implementa un servidor Modbus TCP para cada shuttle utilizando `tokio-modbus`. Cada servidor escucha en un puerto diferente y permite a los clientes leer y escribir en los registros del shuttle correspondiente.

- **`modules/services/`:** Contiene la lógica de los servicios que se exponen a través de los servidores.
    - **`autosat.rs`:** Implementa `AutosatService`, que gestiona las peticiones Modbus para un shuttle específico, actuando como un puente entre el protocolo Modbus y el estado del shuttle en la simulación.

- **`modules/utils/`:** Contiene utilidades compartidas por el resto de módulos.
    - **`shared_types.rs`:** Define tipos de datos compartidos y seguros para el acceso concurrente, como `SharedShuttle` y `SharedWarehouse` (usando `Arc<Mutex<T>>`).
    - **`utils.rs`:** Proporciona funciones de utilidad, como la inicialización del logger.

- **`Cargo.toml`:** El manifiesto del proyecto Rust. Define las dependencias, que incluyen:
    - `tokio` para el entorno de ejecución asíncrono.
    - `warp` para el servidor HTTP.
    - `tokio-modbus` para el servidor Modbus TCP.
    - `serde` para la serialización/deserialización de datos.
    - `log` y `env_logger` para el logging.
    - `strum` para facilitar el manejo de enums.

- **`Dockerfile`:** Permite construir una imagen de Docker de la aplicación, facilitando su despliegue en un entorno de contenedores.

## Funcionamiento

### Inicialización

Al arrancar, `main.rs` crea una instancia de `Warehouse` con un número determinado de filas (`WarehouseRow`). Cada fila tiene asociado un `Shuttle`.

Para cada shuttle, se crea e inicia un `ModbusServer` en un puerto único (en el ejemplo, 5502, 5503, 5504).

Adicionalmente, se inicia un único `HttpServer` (en el ejemplo, en el puerto 3030) que tiene acceso al estado completo del almacén.

### Interacción

- **Vía HTTP:**
    - Se puede realizar una petición `GET` a la dirección del servidor HTTP (p. ej., `http://localhost:3030/`) para obtener un JSON con el estado detallado de todas las filas del almacén y los shuttles que contienen.

- **Vía Modbus TCP:**
    - Los clientes Modbus pueden conectarse a la dirección y puerto de un shuttle específico.
    - A través del protocolo Modbus, los clientes pueden leer o escribir en los registros del shuttle, permitiendo así controlar su comportamiento en la simulación. El `AutosatService` se encarga de traducir estas operaciones a cambios en el estado del objeto `Shuttle`.
    - La implementación permite múltiples conexiones de clientes a un mismo shuttle simultáneamente, gestionando el acceso concurrente al estado del shuttle de forma segura.
