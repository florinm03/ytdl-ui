const APP_URL = "http://localhost:3000";

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: "send-to-downloader",
    title: "Send link to Downloader",
    contexts: ["page", "link"],
  });
});

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "send-to-downloader") {
    // If user right-clicked a specific link, use linkUrl; otherwise use current tab URL
    const urlToSend = info.linkUrl || info.pageUrl || tab.url;
    if (urlToSend) {
      const targetUrl = `${APP_URL}/?q=${encodeURIComponent(urlToSend)}`;
      chrome.tabs.create({ url: targetUrl });
    }
  }
});
