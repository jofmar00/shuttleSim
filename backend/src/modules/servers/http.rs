use std::{net::SocketAddr, sync::{Arc} };
use log::info;
use warp::{reply::Json, Filter};
use crate::modules::{utils::shared_types::{SharedWarehouse}};


pub struct HttpServer {
    warehouse: SharedWarehouse,
    socket_addr: SocketAddr,
}

impl HttpServer {
    pub fn new(warehouse: SharedWarehouse, socket_addr: SocketAddr) -> Arc<Self> {
        Arc::new(Self {
            warehouse,
            socket_addr
        })
    }

    pub async fn init(self: Arc<Self>) {
        info!("Starting HTTP server at {}...", self.socket_addr);

        // Peticion GET -> Informacion de la simulacion
        let server_warehouse= self.clone();
        let warehouse_route = warp::any()
            .map(move || server_warehouse.get_warehouse_data());

        let cors_policy = warp::cors()
            .allow_any_origin();

        let routes = warehouse_route.with(cors_policy);
        warp::serve(routes).run(self.socket_addr).await
    }
 
    fn get_warehouse_data(&self) -> Json {
        warp::reply::json(&self.warehouse.lock().unwrap().rows)
    }

}
