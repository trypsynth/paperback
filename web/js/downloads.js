(async () => {
  const owner = "trypsynth";
  const repo = "paperback";
  const stableEl = document.getElementById("latest-stable");
  const devEl = document.getElementById("latest-dev");
  const historyEl = document.getElementById("stable-history");

  const fetchJSON = async url => {
    const res = await fetch(url);
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    return res.json();
  };

  const getReleases = () => fetchJSON(`https://api.github.com/repos/${owner}/${repo}/releases?per_page=50`);

  // Which system the visitor is on, to offer its download first, or on a phone or tablet its store. Chrome and Edge say
  // whether a PC is ARM; other browsers don't, so they get the x64 build, which ARM PCs also run.
  const detectSystem = async () => {
    const agent = navigator.userAgent;
    const platform = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || "";
    if (/iPhone|iPad|iPod/.test(agent) || (/Mac/.test(platform) && navigator.maxTouchPoints > 1)) return { os: "ios" };
    if (/Android/.test(agent)) return { os: "android" };
    let arm = /aarch64|arm64/i.test(agent);
    try {
      if (navigator.userAgentData && navigator.userAgentData.getHighEntropyValues) {
        const { architecture } = await navigator.userAgentData.getHighEntropyValues(["architecture"]);
        arm = architecture === "arm";
      }
    } catch (e) {
      // Without the hint, the guess from the user agent stands.
    }
    if (/Win/.test(platform)) return { os: "windows", arm };
    if (/Mac/.test(platform)) return { os: "mac", arm };
    if (/Linux/.test(platform)) return { os: "linux", arm };
    return null;
  };

  const fmtSize = bytes => `${Math.round(bytes / 1048576)} MB`;

  const fmtCount = n => `downloaded ${n.toLocaleString("en")} ${n === 1 ? "time" : "times"}`;

  // "paperback.zip"/"paperback_setup.exe" are unsuffixed duplicates of the x64 build, kept
  // in the release only so pre-ship-shape (0.8.5 and earlier) clients' exact-name update
  // check still finds a match. Hide them here so the site doesn't list x64 twice.
  const legacyAssetNames = new Set(["paperback.zip", "paperback_setup.exe"]);

  // One row per download: the link, then the count as quiet text beside it.
  const row = (url, label, count) =>
    count === null ? `<li><a href="${url}">${label}</a></li>` : `<li><a href="${url}">${label}</a>, <span class="count">${fmtCount(count)}</span></li>`;

  // Signatures are left out because the updater fetches one with every download, which would count each download twice. The legacy duplicates stay in, since old clients really downloaded them.
  const releaseTotal = release =>
    (release.assets ?? []).filter(a => !a.name.toLowerCase().endsWith(".minisig")).reduce((sum, a) => sum + a.download_count, 0);

  // Each development build replaces the last, so its counts start again from nothing every time and say nothing about it.
  // `showHeading` is off where a heading in the summary that opens the section already names it.
  const render = (release, label, subtitle = "", showMac = false, showCounts = true, showHeading = true, system = null, allTotal = null) => {
    const assets = (release.assets ?? []).filter(a => !legacyAssetNames.has(a.name.toLowerCase()));
    const exes = assets.filter(a => a.name.toLowerCase().endsWith(".exe"));
    const winZips = assets.filter(a => a.name.toLowerCase().endsWith(".zip"));
    const linuxTarballs = assets.filter(a => a.name.toLowerCase().endsWith(".tar.gz"));
    const linuxAppImages = assets.filter(a => a.name.toLowerCase().endsWith(".appimage"));
    const macDmg = assets.find(a => a.name.toLowerCase().endsWith(".dmg"));
    const version = release.tag_name.replace(/^v/, "");
    // Most people don't know which kind of processor they have. The button above picks for them, so here the plain
    // name is the usual build and only the ARM one says so.
    const arm = name => name.toLowerCase().includes("arm64");
    const count = a => showCounts ? a.download_count : null;
    const total = releaseTotal(release);
    const archOrder = name => name.toLowerCase().includes("arm64") ? 1 : 0;
    const byArch = list => list.sort((a, b) => archOrder(a.name) - archOrder(b.name));
    const rows = [
      ...byArch(exes).map(a => row(a.browser_download_url, arm(a.name) ? "Windows installer for ARM PCs" : "Windows installer", count(a))),
      ...byArch(winZips).map(a => row(a.browser_download_url, `Windows, no install needed${arm(a.name) ? ", for ARM PCs" : ""} (.zip)`, count(a))),
      ...(showMac && macDmg ? [row(macDmg.browser_download_url, "Mac, for Apple silicon and Intel (.dmg)", count(macDmg))] : []),
      ...byArch(linuxAppImages).map(a => row(a.browser_download_url, arm(a.name) ? "Linux AppImage for ARM" : "Linux AppImage", count(a))),
      ...byArch(linuxTarballs).map(a => row(a.browser_download_url, `Linux archive${arm(a.name) ? " for ARM" : ""} (.tar.gz)`, count(a))),
    ];
    const isArm = a => a.name.toLowerCase().includes("arm64");
    const pick = list => (system && system.arm && list.find(isArm)) || list.find(a => !isArm(a)) || list[0];
    const primary = !system
      ? null
      : system.os === "windows" && exes.length
        ? { asset: pick(exes), label: "Download for Windows", note: system.arm ? "Installer for ARM PCs" : "Installer for Windows 10 and 11" }
        : system.os === "mac" && macDmg
          ? { asset: macDmg, label: "Download for Mac", note: "For macOS 15 and later, on Apple silicon and Intel" }
          : system.os === "linux" && linuxAppImages.length
            ? { asset: pick(linuxAppImages), label: "Download for Linux", note: "AppImage, which runs on most Linux systems" }
            : null;
    // None of the files below runs on a phone, so there the store comes first.
    const store = !system
      ? null
      : system.os === "android"
        ? { url: "https://play.google.com/store/apps/details?id=dev.paperback.android", label: "Get it on Google Play", note: "$19.99, for Android 7 and later" }
        : system.os === "ios"
          ? { url: "https://apps.apple.com/app/id6775220909", label: "Get it on the App Store", note: "$19.99, for iPhone and iPad on iOS 17 and later" }
          : null;
    const primaryHtml = primary
      ? `<p class="primary-download"><a class="button" href="${primary.asset.browser_download_url}">${primary.label}</a><span class="size">${primary.note}, ${fmtSize(primary.asset.size)}</span></p>`
      : store
        ? `<p class="primary-download"><a class="button" href="${store.url}">${store.label}</a><span class="size">${store.note}</span></p>`
        : "";
    // The count leaves out the stores' own downloads, so on a phone it goes under the computer versions' heading, not the store button.
    const totalHtml = showCounts
      ? `<p class="total">${total.toLocaleString("en")} ${total === 1 ? "download" : "downloads"}${allTotal === null ? "" : ` of this version, ${allTotal.toLocaleString("en")} of every version`}</p>`
      : "";
    // The development build's tag is "latest", which says nothing a reader needs after its name.
    const heading = release.tag_name === "latest" ? label : `${label} ${version}`;
    return `
      ${showHeading ? `<h3>${heading}</h3>` : ""}
      ${subtitle ? `<p class="subtitle">${subtitle}</p>` : ""}
      ${primaryHtml}
      ${store ? "" : totalHtml}
      ${primaryHtml ? `<h4>${store ? "For Windows, Mac, and Linux, free" : "All downloads"}</h4>` : ""}
      ${store ? totalHtml : ""}
      <ul>
        ${rows.join("\n        ")}
        <li><a href="${release.html_url}">Release notes on GitHub</a></li>
      </ul>
    `.trim();
  };

  try {
    const [releases, system] = await Promise.all([getReleases(), detectSystem()]);
    if (!Array.isArray(releases) || releases.length === 0) throw new Error("empty");
    const isStable = r => /^v?\d+(\.\d+){1,3}$/.test(r.tag_name);
    const stable = releases.find(isStable);
    const dev = releases.find(r => r.tag_name === "latest");
    const previousStable = releases.filter(isStable).slice(1);
    // Every stable release's downloads, counted the same way as each release's own. The request above fetches 50
    // releases, which covers every one so far.
    const allTotal = releases.filter(isStable).reduce((sum, r) => sum + releaseTotal(r), 0);
    stableEl.innerHTML = stable ? render(stable, "Paperback", "The current version, for everyone", true, true, true, system, allTotal) : "No stable release found.";
    devEl.innerHTML = dev ? render(dev, "Development Build", "", true, false, false) : "No development builds found.";
    if (previousStable.length > 0) {
      // One line per release, linking to its page on GitHub, which lists every file it had.
      const items = previousStable.map(r => row(r.html_url, `Version ${r.tag_name.replace(/^v/, "")}`, releaseTotal(r)));
      historyEl.innerHTML = `
        <details>
          <summary><h3>Previous stable releases</h3></summary>
          <ul>
            ${items.join("\n            ")}
          </ul>
        </details>
      `;
    } else {
      historyEl.innerHTML = "";
    }
  } catch (err) {
    console.log(err);
    const msg = `Unable to load releases. See <a href="https://github.com/${owner}/${repo}/releases">GitHub</a>.`;
    stableEl.innerHTML = msg;
    devEl.innerHTML = msg;
    if (historyEl) historyEl.innerHTML = "";
  }
})();
