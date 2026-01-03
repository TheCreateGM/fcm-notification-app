import { invoke } from "@tauri-apps/api/core";

let greetInputEl: HTMLInputElement | null;
let greetMsgEl: HTMLElement | null;
let fcmTokenEl: HTMLElement | null;

async function greet() {
  if (greetMsgEl && greetInputEl) {
    // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    greetMsgEl.textContent = await invoke("greet", {
      name: greetInputEl.value,
    });
  }
}

async function getFCMToken() {
  if (fcmTokenEl) {
    try {
      const result = await invoke("get_fcm_token");
      fcmTokenEl.textContent = `FCM Token: ${(result as any).token}`;
      fcmTokenEl.style.color = "#4CAF50";
    } catch (error) {
      fcmTokenEl.textContent = `Error getting FCM token: ${error}`;
      fcmTokenEl.style.color = "#f44336";
    }
  }
}

window.addEventListener("DOMContentLoaded", () => {
  greetInputEl = document.querySelector("#greet-input");
  greetMsgEl = document.querySelector("#greet-msg");
  fcmTokenEl = document.querySelector("#fcm-token");
  
  document.querySelector("#greet-form")?.addEventListener("submit", (e) => {
    e.preventDefault();
    greet();
  });
  
  document.querySelector("#get-fcm-token")?.addEventListener("click", (e) => {
    e.preventDefault();
    getFCMToken();
  });
});
