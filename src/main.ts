import { invoke } from "@tauri-apps/api/core";

interface DnsStatus {
  protected: boolean;
  level: string;
  primary_dns: string;
  secondary_dns: string;
}

interface DnsResult {
  success: boolean;
  message: string;
}

const statusIcon = document.getElementById("status-icon")!;
const statusText = document.getElementById("status-text")!;
const statusDetail = document.getElementById("status-detail")!;
const toggleBtn = document.getElementById("toggle-btn") as HTMLButtonElement;
const btnText = document.getElementById("btn-text")!;
const levelSelect = document.getElementById("protection-level") as HTMLSelectElement;
const loading = document.getElementById("loading")!;

const dnsLabels: Record<string, { name: string; desc: string }> = {
  basic: { name: "AdGuard DNS", desc: "Blocks ads and common trackers" },
  strict: { name: "NextDNS", desc: "Blocks more trackers and telemetry" },
  none: { name: "Default DNS", desc: "Your original DNS settings" }
};

async function updateStatus() {
  showLoading(true);
  try {
    const status: DnsStatus = await invoke("get_dns_status");
    
    if (status.protected) {
      statusIcon.className = "status-icon protected";
      statusText.className = "status-text protected";
      statusText.textContent = "Protected";
      
      const label = dnsLabels[status.level] || dnsLabels.basic;
      statusDetail.textContent = `${label.name} is active`;
      
      toggleBtn.className = "toggle-btn enabled";
      btnText.textContent = "Disable Protection";
      levelSelect.value = status.level;
    } else {
      statusIcon.className = "status-icon not-protected";
      statusText.className = "status-text not-protected";
      statusText.textContent = "Not Protected";
      statusDetail.textContent = "Click below to enable protection";
      
      toggleBtn.className = "toggle-btn disabled";
      btnText.textContent = "Enable Protection";
    }
  } catch (error) {
    console.error("Failed to get DNS status:", error);
    statusText.textContent = "Error";
    statusDetail.textContent = "Could not read DNS status";
  }
  showLoading(false);
}

async function toggleProtection() {
  showLoading(true);
  try {
    const status: DnsStatus = await invoke("get_dns_status");
    
    let result: DnsResult;
    if (status.protected) {
      result = await invoke("reset_dns");
    } else {
      const level = levelSelect.value;
      result = await invoke("set_dns", { level });
    }
    
    if (result.success) {
      await updateStatus();
    } else {
      alert("Failed: " + result.message);
    }
  } catch (error) {
    console.error("Toggle failed:", error);
    alert("Error: " + error);
  }
  showLoading(false);
}

function showLoading(show: boolean) {
  loading.classList.toggle("hidden", !show);
  toggleBtn.disabled = show;
}

window.addEventListener("DOMContentLoaded", () => {
  updateStatus();
  
  toggleBtn.addEventListener("click", toggleProtection);
  
  levelSelect.addEventListener("change", async () => {
    const status: DnsStatus = await invoke("get_dns_status");
    if (status.protected) {
      showLoading(true);
      try {
        const level = levelSelect.value;
        const result: DnsResult = await invoke("set_dns", { level });
        if (result.success) {
          await updateStatus();
        } else {
          alert("Failed: " + result.message);
        }
      } catch (error) {
        alert("Error: " + error);
      }
      showLoading(false);
    }
  });
});