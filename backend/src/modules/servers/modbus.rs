use std::{net::SocketAddr, process::exit};
use log::{error, info};
use tokio::net::{TcpListener};
use tokio_modbus::server::tcp::{accept_tcp_connection, Server};
use crate::modules::{services::autosat::autosat::AutosatService, utils::shared_types::{SharedShuttle, SharedWarehouse}};

/// Estructura de datos que representa un Servidor de un robot Shuttle.
/// 
/// Para cada nueva conexion TCP establecida con el servidor, crea un nuevo servicio `ShuttleService` que gestionará
/// las lecturas y escrituras al shuttle. Esto con el objetivo de que más de un cliente pueda interactuar con un mismo
/// shuttle al mismo tiempo. La exclusión mutua entre clientes se asegura gracias a que todos los clientes de un servidor 
/// comparten la estructura de datos `Mutex<Shuttle>`.
pub struct ModbusServer {
    shuttle: SharedShuttle,
    warehouse: SharedWarehouse,
    socket_addr: SocketAddr
}

impl ModbusServer {
    pub fn new(shuttle: SharedShuttle, warehouse: SharedWarehouse, socket_addr: SocketAddr) -> Self {
        Self { 
            shuttle,
            warehouse,
            socket_addr
        }
    }
    
    /// Inicia la escucha del servidor en la direccion especificada por el `socket_addr`
    pub async fn init(&self) {
        info!("Starting modbus server at {}...", self.socket_addr);
        let listener = TcpListener::bind(self.socket_addr).await.unwrap_or_else(|err|{
            error!("{err}");
            exit(1);
        });

        let new_service = |_socket_addr| {
            Ok(Some(AutosatService::new(self.shuttle.clone(), self.warehouse.clone())))
        };
        let on_connected = |stream, socket_addr| async move {
            accept_tcp_connection(stream, socket_addr, new_service)
        };
        let on_process_error = |err| {
            error!("{err}");
        };

        let server = Server::new(listener);
        let _ = server.serve(&on_connected, on_process_error).await;
    }
}
