/// <reference types="vite/client" />
import type { RedisApi, WindowApi } from './api/tauriBridge'

declare global {
  interface Window {
    redisApi: RedisApi
    windowApi: WindowApi
  }
}

export {}
