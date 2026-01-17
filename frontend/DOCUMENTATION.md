# ShuttleSim Documentation

## Project Overview

ShuttleSim is a web-based 3D simulation of a warehouse environment. It visualizes the operation of automated shuttles that move pallets within a racking system. The application is built with Vue.js and three.js for the frontend, and it communicates with a backend service to get the state of the warehouse and the missions for the shuttles.

## Features

*   **3D Visualization**: A real-time 3D representation of the warehouse, including rails, pallets, and shuttles.
*   **Dynamic Data**: The simulation is driven by data fetched from a backend service, which is polled for updates every second.
*   **Shuttle Missions**: Shuttles can perform different missions, such as "Storing", "Retrieving", and "MoveToFrontOfRack". These missions are animated in the 3D scene.
*   **Interactive UI**: The user can view the status and registers of each shuttle.

## Project Structure

```
/
├── public/               # Static assets (3D models, textures)
├── src/
│   ├── assets/           # CSS files
│   ├── components/       # Vue components
│   │   ├── Sidebar/      # Sidebar components
│   │   ├── Globe.vue     # 3D globe component
│   │   ├── Landing.vue   # Landing page
│   │   └── Simulation.vue# Main simulation component
│   ├── router/           # Vue Router configuration
│   ├── App.vue           # Root Vue component
│   └── main.js           # Application entry point
├── .gitignore
├── Dockerfile
├── index.html
├── package.json
├── README.md
└── vite.config.js
```

## Components

### `App.vue`

The root component of the application. It contains the `<router-view>` which renders the component for the current route.

### `Landing.vue`

The landing page of the application. It displays a title and a button to start the simulation. When the button is clicked, it navigates to the `/simulation` route. It also features a 3D globe in the background, rendered by the `Globe.vue` component.

### `Globe.vue`

A component that renders a 3D globe using `three.js`. This is used as a background for the `Landing.vue` component.

### `Simulation.vue`

This is the core component of the application. It is responsible for:

*   **Fetching data**: It communicates with the backend at `http://127.0.0.1:3030` to get the warehouse layout and shuttle missions.
*   **3D Scene**: It sets up a `three.js` scene with a camera, lighting, and a background.
*   **Model Loading**: It loads 3D models for the pallets (`pallet.obj` and `pallet.mtl`) and shuttles (`shuttle.glb`).
*   **Object Placement**: It dynamically places the rails, pallets, and shuttles in the scene based on the data received from the backend.
*   **Animation**: It runs an animation loop to render the scene and update the position of the objects.
*   **Missions**: It defines functions to animate the shuttles based on the missions received from the backend. The supported missions are `Storing`, `Retrieving`, and `MoveToFrontOfRack`.

### `Sidebar/Sidebar.vue`

A sidebar component that provides a tabbed interface to switch between the "Analysis" and "Registers" views.

### `Sidebar/Analysis.vue`

A placeholder component for the "Analysis" view.

### `Sidebar/Registers.vue`

A placeholder component for the "Registers" view. It is intended to display the registers of the shuttles.

## Backend Integration

The frontend communicates with a backend service to get the state of the warehouse.

*   **URL**: `http://127.0.0.1:3030`
*   **Polling**: The frontend polls the backend every second to check for updates.
*   **Data Format**: The backend is expected to return a JSON object with the warehouse data. The structure of this object is used to build the 3D scene and trigger the shuttle missions.

## Getting Started

1.  **Install dependencies**:
    ```sh
    npm install
    ```
2.  **Run the development server**:
    ```sh
    npm run dev
    ```
    The application will be available at `http://localhost:3000`.

3.  **Build for production**:
    ```sh
    npm run build
    ```

## Dependencies

*   **vue**: A progressive JavaScript framework for building user interfaces.
*   **vue-router**: The official router for Vue.js.
*   **three**: A JavaScript 3D library.
*   **tailwindcss**: A utility-first CSS framework.
*   **vite**: A build tool that provides a faster and leaner development experience for modern web projects.
*   **daisyui**: A Tailwind CSS component library.
*   **dat.gui**: A lightweight graphical user interface for changing variables in JavaScript.
*   **loadsh**: A modern JavaScript utility library delivering modularity, performance & extras.
