<script setup>
import { onMounted, onBeforeUnmount, ref } from 'vue'
import * as THREE from 'three'

let vantaEffect = null
const vantaRef = ref(null)

onMounted(async () => {
  // Importamos THREE primero
  const THREE = await import('three')

  // Cargamos el script de Vanta directamente en el DOM
  const script = document.createElement('script')
  script.src = 'https://cdn.jsdelivr.net/npm/vanta@latest/dist/vanta.globe.min.js'
  document.body.appendChild(script)

  script.onload = () => {
    if (window.VANTA) {
      vantaEffect = window.VANTA.GLOBE({
        el: vantaRef.value,
        THREE: THREE,
        mouseControls: true,
        touchControls: true,
        gyroControls: false,
        minHeight: 200.0,
        minWidth: 200.0,
        scale: 1.0,
        scaleMobile: 1.0,

        // Colores
        color: 0xffffff,
        backgroundColor: 0x0b1a2d,
        color2: 0xffffff,
        size: 1,
        points: 15.0,
        maxDistance: 20.0,
        spacing: 15.0   
      })
    } else {
      console.error("VANTA no está disponible en window.")
    }
  }
})

onBeforeUnmount(() => {
  if (vantaEffect) vantaEffect.destroy()
})
</script>

<template>
  <div ref="vantaRef" class="absolute inset-0 -z-10"></div>
</template>

<style scoped>
div {
  width: 100%;
  height: 100%;
  position: absolute;
  top: 0;
  left: 0;
}
</style>