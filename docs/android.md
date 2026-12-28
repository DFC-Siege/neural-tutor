# Android app

The app in `mobile` opens the address of your server, so it always shows the version that runs there. It needs a connection. When the server cannot be reached, it shows a page to try again.

Install Node.js, Android Studio and an Android SDK. Then build the app with the address of your server:

```sh
cd mobile
npm ci
SERVER_URL=https://learn.example.com npm run build
```

The app is saved as `mobile/android/app/build/outputs/apk/debug/app-debug.apk`. Copy it to your phone and open it to install.

To try the app in the emulator with a backend on your computer, build the frontend and use `SERVER_URL=http://10.0.2.2:3000`.

Reading aloud needs a [voice engine](voices.md) on the server, because the app has no voices of its own. Links to other websites open in the browser.
