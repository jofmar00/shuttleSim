<script setup>
import { ref, defineEmits } from 'vue';
import { useRouter } from 'vue-router';
import Globe from './Globe.vue';

const router = useRouter();
const emit = defineEmits(['start'])
const visible = ref(true);
const start = () => {
    visible.value = false;
    setTimeout(() => emit('start'), 1000) 
    router.push('/simulation')
}
</script>

<template>
  <transition name="slide-up">
  <div v-if=visible class="relative min-h-screen flex items-center justify-center text-white">
    <!-- Fondo -->
    <Globe/>

    <!-- Contenido -->
    <div class="z-10 text-center bg-black/60 p-8 rounded-xl">
      <h1 class="text-5xl font-bold mb-4">Moontech Industrial Solutions</h1>
      <button to="/simulation" class="bg-blue-500 hover:bg-blue-600 text-white font-semibold py-4 px-4 rounded text-2xl"
            @click="start">
        Shuttle Simulator
      </button>
    </div>
  </div>
  </transition>
</template>

<style>
.slide-up-enter-active,
.slide-up-leave-active {
  transition: transform 0.5s ease, opacity 0.5s ease;
}
.slide-up-enter-from,
.slide-up-leave-to {
  transform: translateY(-100%);
  opacity: 0;
}
.slide-up-enter-to,
.slide-up-leave-from {
  transform: translateY(0);
  opacity: 1;
}
</style>