<script setup>
import { ref } from "vue"
import Analysis from "./Analysis.vue";
import Registers from "./Registers.vue";
const tab = ref("analysis");
</script>
<template>
    <h1 class="mt-6 text-center text-3xl font-sans font-bold">ShuttleSim</h1>
    <p class="text-center font-mono mb-4">Made in Vue & Rust by <p class="font-bold">@jofmar00</p></p>
    <div class="text-center">
        <button class="btn btn-lg"
                :class="{'btn-success' : tab === 'analysis'}"
                @click="tab = 'analysis'">Analisis</button>
        <button class="btn btn-lg"
                :class="{'btn-success' : tab === 'registers'}"
                @click="tab = 'registers'">Registros</button>
    </div>
   
    <Analysis v-if="tab == 'analysis'"/>
    <Registers v-else />
</template>