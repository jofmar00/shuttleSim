use std::{collections::HashMap};

use crate::modules::{
    domain::{shuttle::shuttle::Shuttle, warehouse::warehouse::{Warehouse, WarehouseRow}}, servers::{http::HttpServer, modbus::ModbusServer}, services::autosat::autosat::AutosatService, utils::utils::{init_logger, print_title}
};
pub mod modules;

#[tokio::main]
async fn main() {
    print_title();
    init_logger();

    // -----------------------
    // Creamos shuttles
    // -----------------------
    let shuttle1 = Shuttle::new(AutosatService::registers());
    let shuttle2 = Shuttle::new(AutosatService::registers());
    let shuttle3 = Shuttle::new(AutosatService::registers());

    // -----------------------
    // Creamos almacen
    // -----------------------
    let fila1 = WarehouseRow::new(33, shuttle1.clone());
    let fila2 = WarehouseRow::new(33, shuttle2.clone());
    let fila3 = WarehouseRow::new(24, shuttle3.clone());
    let filas = HashMap::from([(1, fila1), (2, fila2), (3, fila3)]);
    let warehouse = Warehouse::new(filas);

    // -----------------------
    // Creamos Servidores
    // -----------------------
    let shuttle_server1 = ModbusServer::new(shuttle1.clone(), warehouse.clone(), "0.0.0.0:5502".parse().unwrap());
    let shuttle_server2 = ModbusServer::new(shuttle2.clone(), warehouse.clone(), "0.0.0.0:5503".parse().unwrap());
    let shuttle_server3 = ModbusServer::new(shuttle3.clone(), warehouse.clone(), "0.0.0.0:5504".parse().unwrap());
    let http_server = HttpServer::new(warehouse, "0.0.0.0:3030".parse().unwrap());

    // -----------------------
    // Iniciamos Servidores
    // -----------------------
    let _ = tokio::join!{
        shuttle_server1.init(),
        shuttle_server2.init(),
        shuttle_server3.init(),
        http_server.init()
    };
}
