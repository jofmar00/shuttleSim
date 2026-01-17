<script setup>
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls'
import { OBJLoader } from 'three/examples/jsm/loaders/OBJLoader';
import { MTLLoader } from 'three/examples/jsm/loaders/MTLLoader';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader';
import { RouterLink } from 'vue-router';
import { onBeforeUnmount, onMounted, ref } from 'vue'
import isEqual from 'loadsh/isEqual'
import Sidebar from './Sidebar/Sidebar.vue';

function delay(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}
// -----------------------
// Globals
// -----------------------
const dataLoaded = ref(true);
const canvas_container = ref(null);
const canvas_div = ref(null);
const shuttleInfo = ref(null);
const scene = new THREE.Scene();

// -----------------------
// Constants
// -----------------------
const RAILS = { width: 0.6, height: 0.6, depth: 70 };
const SHUTTLE = { width: 3, height: 3, depth: 3 };
const PALLET = { width: 6, height: 6, depth: 6};
const CAMERA_POSITION = {x: 0, y: 20, z: 40};
const RAIL_SEPARATION = 10;
const PALLET_SEPARATION = 1;
const SHUTTLE_SPEED = 1;

const backend_url = 'http://127.0.0.1:3030';
const texture_loader = new THREE.TextureLoader();
const obj_loader = new OBJLoader();
const mtl_loader = new MTLLoader();
const gltf_loader = new GLTFLoader();

// -----------------------
// Mesh Data 
// -----------------------
let shuttles = {};
let rows_warehouse = {};

// -----------------------
// Models templates
// -----------------------
let palletTemplate = null;
let shuttleTemplate = null;

// -----------------------
// Fetch Data 
// -----------------------
let warehouse_data = ref({});
onMounted(() => loadScene());
onBeforeUnmount(() => {
    document.removeChild(document.getElementsByTagName('canvas'));
});

// -----------------------
// Model loading
// -----------------------
async function loadScene() {
    try {
        const response = await fetch(backend_url);
        warehouse_data.value = await response.json();
        dataLoaded.value = true;
        await loadPalletTemplate();
        await loadShuttleTemplate();
        loadObjects();
    }
    catch(error) {
        dataLoaded.value = false;
        console.error(error)
    }
}

function loadPalletTemplate() {
    return new Promise((resolve) => {
        mtl_loader.load('pallet.mtl', (materials) => {
            materials.preload();
            obj_loader.setMaterials(materials);
            obj_loader.load('pallet.obj', (obj) => {
                palletTemplate = obj;
                obj.castShadow = true;
                obj.receiveShadow = true;
                obj.scale.set(PALLET.depth , PALLET.height , PALLET.width );
                resolve();
            });
        });
    });
}

function loadShuttleTemplate() {
    return new Promise((resolve) => {
        gltf_loader.load('shuttle.glb', (gltf) => {
            shuttleTemplate = gltf.scene;
            shuttleTemplate.scale.set(SHUTTLE.depth , SHUTTLE.height , SHUTTLE.width);
            shuttleTemplate.rotation.y = Math.PI / 2;
            resolve();
        })
    })
}

function loadObjects() {
// -----------------------
// Textures
// -----------------------
const floor_texture = texture_loader.load('floor_texture.jpg');
const rail_texture = texture_loader.load('rail_texture.jpg');
floor_texture.wrapS = THREE.RepeatWrapping
floor_texture.wrapT = THREE.RepeatWrapping
floor_texture.repeat.set(4, 4);

rail_texture.wrapS = THREE.RepeatWrapping
rail_texture.repeat.set(4, 4);

// -----------------------
// Scene
// -----------------------
const camera = new THREE.PerspectiveCamera(75, canvas_div.value.clientWidth / canvas_div.value.clientHeight, 0.1, 1000);
const renderer = new THREE.WebGLRenderer({canvas: canvas_container.value});

camera.position.x = CAMERA_POSITION.x;
camera.position.y = CAMERA_POSITION.y;
camera.position.z = CAMERA_POSITION.z;


renderer.setSize(canvas_div.value.clientWidth, canvas_div.value.clientHeight);
window.addEventListener('resize', () => {
        renderer.setSize(canvas_div.value.clientWidth, canvas_div.value.clientHeight);
        camera.aspect = canvas_div.value.clientWidth / canvas_div.value.clientHeight;
        camera.updateProjectionMatrix();
    }, false);

// -----------------------
// Light
// -----------------------
const light = new THREE.DirectionalLight(0xFFFFFF, 3);
const ambientLight = new THREE.AmbientLight(0xffffff, 0.5);

light.position.set(-1, 2, 4);

scene.add(light);
scene.add(ambientLight);

// -----------------------
// BackGround
// -----------------------
texture_loader.load('background.jpg', (texture) => {
    texture.mapping = THREE.EquirectangularReflectionMapping;

    scene.background = texture;
    scene.environment = texture;
})
// -----------------------
// Rails
// -----------------------
const railGeometry = new THREE.BoxGeometry(RAILS.depth, RAILS.height, RAILS.width);
const railMaterial = new THREE.MeshStandardMaterial({ map: rail_texture, roughness: 0.25, metalness: 0.5});

Object.keys(warehouse_data.value).forEach((_, i) => {
    const leftRail = new THREE.Mesh(railGeometry, railMaterial);
    const rightRail = new THREE.Mesh(railGeometry, railMaterial);

    const position_y = RAILS.height / 2;
    leftRail.position.set(0, position_y, (-10 + RAILS.width / 2 + RAIL_SEPARATION*i));
    rightRail.position.set(0, position_y,(-10 +  5 - RAILS.width / 2 + RAIL_SEPARATION*i));

    scene.add(leftRail);
    scene.add(rightRail);
});

// -----------------------
// Pallets
// -----------------------
Object.entries(warehouse_data.value).forEach(([key, row], i) => {
    for (let j = 0; j < row.pallets; j++) {
            const obj = palletTemplate.clone();
            const position_y =  RAILS.height;
            const position_z = (-RAIL_SEPARATION + 2.5 + RAIL_SEPARATION * i);
            const position_x = ((RAILS.depth - PALLET.depth) / 2 - ((PALLET.depth+ PALLET_SEPARATION) * j));

            obj.position.set(position_x, position_y, position_z)
            scene.add(obj);

            if (!rows_warehouse[i]) rows_warehouse[i] = {}
            rows_warehouse[i][j] = { mesh: obj };
    }
})

// ----------------------
// Shuttles
// -----------------------
Object.entries(warehouse_data.value).forEach(([key, row], i) => {
    const shuttle = shuttleTemplate.clone(true);

    const start_x = (-RAILS.depth + SHUTTLE.depth) / 2;
    shuttle.position.y = 0;
    shuttle.position.x = row.shuttle_position == 0 ? start_x : (-start_x - ((row.max_pallets - row.shuttle_position - 1) * (PALLET.depth + PALLET_SEPARATION))); 
    shuttle.position.z = (-RAIL_SEPARATION + 2.5 + RAIL_SEPARATION*i);

    scene.add(shuttle);
    shuttles[i] = { mesh: shuttle };
});

// -----------------------
// Controles
// -----------------------
const controls = new OrbitControls(camera, renderer.domElement);
controls.enableDamping = false;
controls.rotateSpeed = 0.5
controls.enablePan = true;
controls.dampingFactor = 0.05;
controls.target.set(0, 0, 0);
controls.update();

// Start animation
async function animate() {
    renderer.render(scene, camera);
}
renderer.setAnimationLoop(animate);
}

// -----------------------
// Misiones
// -----------------------
async function retrievePallet(id = 1) {
    console.log(`Iniciando mision retrieve pallet en shuttle: ${id}`);
    const shuttle = shuttles[id].mesh;
    const palletId = Math.max(...Object.keys(rows_warehouse[id]).map(Number));
    const pallet = rows_warehouse[id][palletId].mesh;

    // Vamos al pallet
    while (shuttle.position.x < pallet.position.x) {
        shuttle.position.x += 0.1;
        await delay(16);
    }
    // Nos situamos debajo del pallet
    await delay(1000);

    // Pillamos el pallet y volvemos
    while (shuttle.position.x > -(RAILS.depth - SHUTTLE.depth) / 2) {
        shuttle.position.x -= 0.1;
        pallet.position.x -= 0.1;
        await delay(16)
    }

    // Esperamos 1s y quitamos el pallet
    await delay(1000);
    scene.remove(pallet);
    delete rows_warehouse[id][palletId];
}

async function storePallet(id = 0) {
    console.log(`Iniciando mision store pallet en shuttle: ${id}`);
    const shuttle = shuttles[id].mesh;
    const lastPalletId = Math.max(...Object.keys(rows_warehouse[id]).map(Number));
    const lastPallet = rows_warehouse[id][lastPalletId].mesh;

    // Creamos el pallet que vamos a guardar
    let pallet = palletTemplate.clone(true);
    const position_y = RAILS.height;
    const position_z = shuttle.position.z;
    const position_x = shuttle.position.x;
    pallet.scale.set(PALLET.depth, PALLET.height, PALLET.width)
    pallet.position.set(position_x, position_y, position_z)
    scene.add(pallet);
    if (!rows_warehouse[id]) rows_warehouse[i] = {}
    rows_warehouse[id][lastPalletId + 1] = { mesh: pallet };

    await delay(1000);

    // Avanzamos hasta una posicion antes del ultimo pallet
    await new Promise((resolve) => {
        const targetX = lastPallet.position.x - (PALLET.depth + PALLET_SEPARATION);
        let lastTime = performance.now();
        function step(now) {
            const deltaTime = (now - lastTime) / 1000;
            lastTime = now;
            if (shuttle.position.x < targetX) {
                shuttle.position.x += SHUTTLE_SPEED * deltaTime;
                pallet.position.x += SHUTTLE_SPEED * deltaTime;
                requestAnimationFrame(step);
            } else {
                shuttle.position.x = targetX
                pallet.position.x = targetX;
                resolve();
            }
        }
        requestAnimationFrame(step);
    });
}

async function goFrontRack(id = 2) {
    console.log(`Iniciando mision go front rack en shuttle: ${id}`);
    const shuttle = shuttles[id].mesh;
    
    // Avanzamos a el principio
    await new Promise((resolve) => {
        const targetX = -(RAILS.depth - SHUTTLE.depth) / 2;
        let lastTime = performance.now();
        function step(now) {
            const deltaTime = (now - lastTime) / 1000;
            lastTime = now;
            if (shuttle.position.x > targetX) {
                shuttle.position.x -= SHUTTLE_SPEED * deltaTime;
                requestAnimationFrame(step);
            } else {
                shuttle.position.x = targetX;
                resolve();
            }
        }
        requestAnimationFrame(step);
    });
}

// -----------------------
// Polling cycle
// -----------------------
setInterval(async () => {
    try {
        const new_warehouse_data = await (await fetch(backend_url)).json();
        if (!isEqual(new_warehouse_data, warehouse_data.value)) {
            Object.entries(new_warehouse_data).forEach(([key, row], i) => {
                // Vamos a comprobar las misiones
                const shuttle_mission = row.shuttle.mission;
                if (row.shuttle.mission != warehouse_data.value[i+1].shuttle.mission) {
                    switch (shuttle_mission) {
                        case "Storing": storePallet(i); break;
                        case "Retrieving": retrievePallet(i); break;
                        case "MoveToFrontOfRack": goFrontRack(i); break;
                    }
                }
            })
            warehouse_data.value = new_warehouse_data;
        }
    }
    catch(error) {
        console.error(error)
    }
}, 1000);
// -----------------------
// HTML helpers 
// -----------------------
function reload() {
    window.location.reload(true);
}

function selectShuttleInfo(id) {
    if (id == shuttleInfo.value) shuttleInfo.value = null;
    else shuttleInfo.value = id
}
</script>

<template>
    <div v-if="!dataLoaded" class="grid min-h-screen place-items-center bg-gray-900 px-6 py-24 sm:py-32 lg:px-8">
      <div class="text-center">
        <h1 class="mt-4 text-5xl font-semibold tracking-tight text-balance text-white sm:text-7xl">No se pudo cargar la simulación</h1>
        <p class="mt-6 text-lg font-medium text-pretty text-gray-400 sm:text-xl/8">Asegurese de que el shuttle_sim está iniciado.</p>
        <div class="mt-10 flex items-center justify-center gap-x-6">
            <RouterLink to="/" class="rounded-md bg-indigo-600 px-3.5 py-2.5 text-sm font-semibold text-white shadow-xs hover:bg-indigo-500 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600 dark:bg-indigo-500 dark:hover:bg-indigo-400 dark:focus-visible:outline-indigo-500">Volver al menú</RouterLink>
            <button @click="reload" class="cursor-pointer rounded-md bg-indigo-600 px-3.5 py-2.5 text-sm font-semibold text-white shadow-xs hover:bg-indigo-500 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-indigo-600 dark:bg-indigo-500 dark:hover:bg-indigo-400 dark:focus-visible:outline-indigo-500">Recargar página</button>
        </div>
      </div>
    </div>

    <div v-else class="flex h-screen">
        <div class="w-3/10">
            <Sidebar/>
        </div>
        <div ref="canvas_div" class="w-7/10">
            <canvas ref="canvas_container">
            </canvas>
        </div>
    </div>
    <div class="absolute top-4 right-4 bg-gray-900 text-white p-4 rounded shadow w-96">
      <h3 class="text-2xl font-bold text-center">Registros</h3>
      <div class="space-y-2 mt-2 text-left">
        <ul class="flex flex-wrap text-sm font-medium text-center justify-between text-gray-500  dark:text-gray-400">
            <li v-for="row in warehouse_data" class="cursor-pointer">
                <a @click="selectShuttleInfo(row.shuttle.id)" :class="{ 'dark:text-blue-500 text-blue-600': shuttleInfo == row.shuttle.id }" class=" inline-block p-2  bg-gray-100 rounded-t-lg active dark:bg-gray-800 text-lg">Shuttle {{ row.shuttle.id }}</a>
            </li>
        </ul>

        <table v-if="shuttleInfo">
            <thead>
                <tr>
                    <th>Estado</th>
                    <th class="font-normal font-mono">{{ warehouse_data[shuttleInfo].shuttle.state }}</th>
                </tr>
                <tr>
                    <th>Mision</th>
                    <th class="font-normal font-mono">{{ warehouse_data[shuttleInfo].shuttle.mission ? warehouse_data[shuttleInfo].shuttle.mission : 'No_mission'}}</th>
                </tr>
                <tr>
                    <th>Registro</th>
                    <th>Valor</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="register in warehouse_data[shuttleInfo].shuttle.registers">
                    <td class="pr-4 font-mono">{{ register.name }}</td>
                    <td class="font-mono">{{ register.value }}</td>
                </tr>
            </tbody>
        </table>
      </div>
    </div>

    <button class="absolute bottom-4 right-4 bg-blue-500 hover:bg-blue-600 text-white font-semibold py-4 px-4 rounded text-2xl"
    @click="reload()">
        Reload
    </button>
</template>
