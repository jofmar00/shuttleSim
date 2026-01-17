import { createRouter, createWebHistory } from 'vue-router'
import Simulation from '@/components/Simulation.vue'
import Landing from '@/components/Landing.vue'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    { path: '/', component: Landing },
    { path: '/simulation', component: Simulation}
  ],
})

export default router
