<template>
  <!-- sov's note:
   THIS IS WHERE YOU CHANGE OVERLAY FRONTEND 
   YOU CAN USE TAURI'S INVOKE AND EMIT COMMANDS VIA OVERLAY.
   
   REMINDER: OVERLAY WILL NOT SHOW UNDER FULLSCREEN APPS
   DUE TO IT NOT HOOKING INTO THE GRAPHICS API (D3D, Vk, OGL).
  -->
  <div class="w-full h-full pointer-events-none select-none">
    <div class="absolute bottom-2 right-2">
      <div
        class="rounded-xl px-4 py-2 text-sm font-medium text-white/90 bg-zinc-900 backdrop-blur border border-white/10 shadow-lg"
      >
        Overlay works! Remove
        <span class="bg-zinc-800 rounded-md px-1.5"
          >transparent !important;</span
        >
        to see the overlay resolution.
      </div>
    </div>
  </div>
</template>
