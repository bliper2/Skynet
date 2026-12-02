async function loadNotice() {
  try {
    const response = await fetch("/skynet/notice");
    if (!response.ok) return;
    const { text } = await response.json();
    const notice = document.getElementById("notice");
    if (text) {
      notice.textContent = text;
      notice.hidden = false;
    }
  } catch {
    // The welcome page remains usable while the host controls restart.
  }
}
loadNotice();
