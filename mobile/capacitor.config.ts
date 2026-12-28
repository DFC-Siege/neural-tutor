import type { CapacitorConfig } from '@capacitor/cli'

const serverUrl = readServerUrl()

const configuration: CapacitorConfig = {
  appId: 'observer.siege.neuraltutor',
  appName: 'Neural Tutor',
  webDir: 'error_page',
  server: {
    url: serverUrl.origin,
    hostname: serverUrl.host,
    androidScheme: serverUrl.protocol.slice(0, -1),
    cleartext: serverUrl.protocol === 'http:',
    errorPath: 'index.html',
  },
  plugins: { SystemBars: { style: 'DARK' } },
}

export default configuration

function readServerUrl(): URL {
  const serverUrl = process.env.SERVER_URL
  if (serverUrl === undefined || !/^https?:\/\//.test(serverUrl) || !URL.canParse(serverUrl)) {
    throw new Error(
      'Set SERVER_URL to the address of your server, such as https://learn.example.com',
    )
  }
  return new URL(serverUrl)
}
