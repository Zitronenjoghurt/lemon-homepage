import {defineConfig} from 'vite'
import vue from '@vitejs/plugin-vue'
import Components from 'unplugin-vue-components/vite'
import {PrimeVueResolver} from 'unplugin-vue-components/resolvers'

export default defineConfig({
    plugins: [
        vue(),
        Components({
            resolvers: [
                PrimeVueResolver()
            ]
        })
    ],
    server: {
        host: true,
        port: 5173,
        allowedHosts: ['localhost', 'vue-dev'],
        hmr: {
            clientPort: 5173,
        },
    },
})