<script setup>
import { ref } from 'vue';
import Landing from './components/Landing.vue';
import Simulation from './components/Simulation.vue';

const showLanding = ref(true)

function handleStart() {
  showLanding.value = false
}

</script>

<template>
  <RouterView/>
</template>
