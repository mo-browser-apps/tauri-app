import { cleanup } from "@testing-library/react"
import { clearMocks } from "@tauri-apps/api/mocks"
import { afterEach } from "vitest"

afterEach(async () => {
  cleanup()
  // Unmounted windows stop listening for events asynchronously, through the mocks.
  await new Promise((resolve) => setTimeout(resolve))
  clearMocks()
})
