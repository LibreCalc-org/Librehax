import { defineConfig } from 'vitepress'

export default defineConfig({
  title: 'Librehax',
  description: 'Flash the LibreCalc bootloader via WebUSB',
  head: [
    ['link', { rel: 'icon', type: 'image/png', href: '/icon.png' }],
  ],
  themeConfig: {
    logo: '/icon.png',
    socialLinks: [
      { icon: 'discord', link: 'https://discord.gg/D8dKsYvVSR' },
      { icon: 'github', link: 'https://github.com/LibreCalc-org/Librehax' },
    ],
  },
})
