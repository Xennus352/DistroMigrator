import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";

export type Locale = "en" | "my";

const STORAGE_KEY = "distromigrator-locale";

const MYANMAR_DICT: Record<string, string> = {
  // Navigation & Global
  "Workspace": "လုပ်ငန်းခွင်",
  "Overview": "ခြုံငုံကြည့်ရှုရန်",
  "Create backup": "အရန်သိမ်းဆည်းရန်",
  "Restore setup": "ပြန်လည်ထည့်သွင်းရန်",
  "App versions": "အက်ပ်ဗားရှင်းများ",
  "Settings": "ဆက်တင်များ",
  "portable setup studio": "သယ်ဆောင်ရလွယ်ကူသော စနစ်ပြင်ဆင်မှု",
  "scans never change your system": "စကန်ဖတ်ခြင်းသည် သင့်စနစ်ကို မပြောင်းလဲပါ",
  "dark": "အမှောင်",
  "light": "အလင်း",
  "scanning host": "စနစ်ကို စကန်ဖတ်နေသည်",
  "system ready": "စနစ်အသင့်ဖြစ်ပြီ",
  "scan is read-only": "စကန်ဖတ်ခြင်းသည် ဖတ်ရှုရန်သာဖြစ်သည်",
  "Rescan system": "စနစ်ကို ပြန်လည်စကန်ဖတ်ရန်",
  "Switch to Myanmar": "မြန်မာဘာသာသို့ ပြောင်းရန်",
  "Undo to English": "အင်္ဂလိပ်ဘာသာသို့ ပြန်ပြောင်းရန်",
  "MY": "မြန်မာ",
  "EN": "EN",

  // Overview
  "Your migration workspace": "သင့်စနစ်ပြောင်းရွှေ့မှု လုပ်ငန်းခွင်",
  "Take your setup with you.": "သင့်စနစ်ဆက်တင်များကို အတူသယ်ဆောင်သွားပါ။",
  "Capture installed apps and configuration in a readable backup. Review the install plan on the destination machine.": "ထည့်သွင်းထားသော အက်ပ်များနှင့် ဆက်တင်များကို ဖတ်ရှုနိုင်သော အရန်ဖိုင်အဖြစ် သိမ်းဆည်းပါ။ ပစ်မှတ်စက်ပေါ်တွင် ပြန်လည်ထည့်သွင်းမည့် အစီအစဉ်ကို စစ်ဆေးပါ။",
  "01 · Create backup": "၀၁ · အရန်သိမ်းဆည်းရန်",
  "Scan this machine": "ဤစက်ကို စကန်ဖတ်ရန်",
  "Find packages and export a portable Markdown file.": "ပက်ကေ့ဂျ်များကို ရှာဖွေပြီး Markdown ဖိုင်အဖြစ် ထုတ်ယူပါ။",
  "02 · Restore setup": "၀၂ · ပြန်လည်ထည့်သွင်းရန်",
  "Import a backup": "အရန်ဖိုင်တင်သွင်းရန်",
  "Map packages, inspect commands, then install.": "ပက်ကေ့ဂျ်များကို တွဲဖက်စစ်ဆေးပြီး ထည့်သွင်းပါ။",
  "Host": "လက်ရှိစက်",
  "Available managers": "အသုံးပြုနိုင်သော မန်နေဂျာများ",
  "Packages scanned": "စကန်ဖတ်ပြီး ပက်ကေ့ဂျ်များ",
  "Config files": "ဆက်တင်ဖိုင်များ",

  // Restore View
  "Import and restore": "တင်သွင်းခြင်းနှင့် ပြန်လည်ထည့်သွင်းခြင်း",
  "Review every package before it touches the system.": "စနစ်ထဲသို့ မထည့်သွင်းမီ ပက်ကေ့ဂျ်တိုင်းကို စစ်ဆေးပါ။",
  "Compare the backup with this machine. Already installed apps are marked and skipped; select the remaining packages to restore.": "အရန်ဖိုင်ကို ဤစက်နှင့် နှိုင်းယှဉ်ပါ။ ထည့်သွင်းပြီးသား အက်ပ်များကို အမှတ်အသားပြထားပြီး ကျန်ပက်ကေ့ဂျ်များ သို့မဟုတ် အပ်ဒိတ်များကို ရွေးချယ်ထည့်သွင်းနိုင်ပါသည်။",
  "Backup loaded and integrity checked": "အရန်ဖိုင်ကို ဖွင့်ပြီး မှန်ကန်မှုစစ်ဆေးပြီးပါပြီ",
  "Legacy backup loaded": "ဗားရှင်းဟောင်း အရန်ဖိုင်ကို ဖွင့်ပြီးပါပြီ",
  "Open a DistroMigrator backup": "DistroMigrator အရန်ဖိုင်ကို ဖွင့်ပါ",
  "Choose a .md file exported by DistroMigrator. A dry-run appears before any package manager runs.": "DistroMigrator မှ ထုတ်ယူထားသော .md ဖိုင်ကို ရွေးချယ်ပါ။ ထည့်သွင်းခြင်းမပြုမီ အစမ်းပြသမှုကို ဦးစွာမြင်ရပါမည်။",
  "Checking backup and installed apps…": "အရန်ဖိုင်နှင့် ထည့်သွင်းပြီးအက်ပ်များကို စစ်ဆေးနေသည်…",
  "Choose another backup": "အခြားအရန်ဖိုင် ရွေးရန်",
  "Import Markdown": "Markdown တင်သွင်းရန်",
  "Source packages": "မူရင်းပက်ကေ့ဂျ်များ",
  "Selected": "ရွေးချယ်ထားသည်",
  "Already installed": "ထည့်သွင်းပြီးသား",
  "Updates available": "အပ်ဒိတ်ရရှိနိုင်သည်",
  "Dry-run preview": "အစမ်းပြသမှု",
  "Package mapping": "ပက်ကေ့ဂျ် တွဲဖက်မှုများ",
  "Check installed apps": "ထည့်သွင်းပြီးအက်ပ်များ စစ်ရန်",
  "Checking…": "စစ်ဆေးနေသည်…",
  "Search packages, managers, or versions…": "ပက်ကေ့ဂျ်၊ မန်နေဂျာ သို့မဟုတ် ဗားရှင်း ရှာဖွေရန်…",
  "Filters": "စစ်ထုတ်ရန်",
  "Clear filters": "စစ်ထုတ်မှုရှင်းရန်",
  "Package managers": "ပက်ကေ့ဂျ် မန်နေဂျာများ",
  "Status": "အခြေအနေ",
  "All installable": "ထည့်သွင်းနိုင်သောအားလုံး",
  "Not installed": "မထည့်သွင်းရသေး",
  "Installed (latest)": "ထည့်သွင်းပြီး (နောက်ဆုံးဗားရှင်း)",
  "Update available": "အပ်ဒိတ်ရရှိနိုင်",
  "Converted (cross-OS)": "အခြား OS မှ ပြောင်းလဲထား",
  "Unavailable": "မရရှိနိုင်ပါ",
  "Selected only": "ရွေးချယ်ထားသည်သာ",
  "Select all installable": "ထည့်သွင်းနိုင်သမျှ အားလုံးရွေးရန်",
  "Select visible": "မြင်ရသမျှ ရွေးရန်",
  "Select updates": "အပ်ဒိတ်များ ရွေးရန်",
  "Unselect all": "အားလုံးပြန်ဖြုတ်ရန်",
  "Unselect visible": "မြင်ရသမျှ ပြန်ဖြုတ်ရန်",
  "Online cross-OS lookup": "အွန်လိုင်း OS ဖြတ်ကျော် ရှာဖွေမှု",
  "Version mode": "ဗားရှင်းရွေးချယ်မှု",
  "Exact imported (default)": "တင်သွင်းသော ဗားရှင်းအတိအကျ (မူလ)",
  "Latest available": "နောက်ဆုံးထွက် ဗားရှင်း",
  "Exact": "မူရင်းဗားရှင်း",
  "Latest": "နောက်ဆုံးဗားရှင်း",
  "Update to latest": "နောက်ဆုံးဗားရှင်းသို့ အပ်ဒိတ်လုပ်ရန်",
  "No installable packages found": "ထည့်သွင်းနိုင်သော ပက်ကေ့ဂျ် မတွေ့ပါ",
  "No packages match your current search and filters.": "သင့်ရှာဖွေမှုနှင့် စစ်ထုတ်မှုနှင့် ကိုက်ညီသော ပက်ကေ့ဂျ် မရှိပါ။",
  "Show more": "ပိုမိုကြည့်ရှုရန်",
  "Show all": "အားလုံးကြည့်ရှုရန်",
  "Collapse": "ပြန်ချုံ့ရန်",
  "Command preview": "အမိန့်ကြိုတင်ကြည့်ရှုမှု",
  "Exactly what will run": "လုပ်ဆောင်မည့် အမိန့်အတိအကျ",
  "Copy": "ကူးယူရန်",
  "Copied": "ကူးယူပြီး",
  "Copy commands": "အမိန့်များ ကူးယူရန်",
  "Arguments are validated and passed directly to the package manager — never through a shell.": "အချက်အလက်များကို စစ်ဆေးပြီး ပက်ကေ့ဂျ်မန်နေဂျာထံ တိုက်ရိုက်ပို့ဆောင်ပါသည် — shell မှတစ်ဆင့် မလုပ်ဆောင်ပါ။",
  "Extract config files": "ဆက်တင်ဖိုင်များ ထုတ်ယူရန်",
  "Extracting…": "ထုတ်ယူနေသည်…",
  "Cancel installation": "ထည့်သွင်းမှု ပယ်ဖျက်ရန်",
  "Installing…": "ထည့်သွင်းနေသည်…",
  "Desktop app required": "Desktop အက်ပ် လိုအပ်သည်",
  "Check every mapping before you install": "မထည့်သွင်းမီ တွဲဖက်မှုတိုင်းကို စစ်ဆေးပါ",

  // Settings & Requirements
  "Preferences and diagnostics": "ဦးစားပေးချက်များနှင့် စစ်ဆေးမှုများ",
  "Keep your workspace current and see what this machine supports.": "သင့်လုပ်ငန်းခွင်ကို အမြဲအသင့်ဖြစ်စေပြီး ဤစက်က ပံ့ပိုးသောအရာများကို ကြည့်ရှုပါ။",
  "Setup": "ပြင်ဆင်မှု",
  "Requirements": "လိုအပ်ချက်များ",
  "Rescan": "ပြန်လည်စကန်ဖတ်ရန်",
  "Install": "ထည့်သွင်းရန်",
  "Ready": "အသင့်ဖြစ်ပြီ",
  "Optional": "ရွေးချယ်နိုင်",
  "Manual": "ကိုယ်တိုင်",
  "Required": "လိုအပ်သည်",
  "Diagnostics": "စစ်ဆေးချက်များ",
  "Export activity log": "လုပ်ဆောင်မှုမှတ်တမ်း ထုတ်ယူရန်",
  "Export Markdown": "Markdown ထုတ်ယူရန်",
  "Preparing…": "ပြင်ဆင်နေသည်…",
  "This machine": "ဤစက်",
  "Show available only": "ရရှိနိုင်သည်များသာ ပြရန်",
  "Portable backup": "သယ်ဆောင်ရလွယ်ကူသော အရန်ဖိုင်",
  "Review before install": "မထည့်သွင်းမီ စစ်ဆေးပါ",

  // App Versions Page
  "Version and packaging": "ဗားရှင်းနှင့် ထုပ်ပိုးမှု",
  "Manage DistroMigrator version, updates, packaging, and removal.": "DistroMigrator ဗားရှင်း၊ အပ်ဒိတ်များ၊ ထုပ်ပိုးမှုနှင့် ဖယ်ရှားခြင်းတို့ကို စီမံခန့်ခွဲပါ။",
  "Current installation": "လက်ရှိ ထည့်သွင်းထားမှု",
  "Installed version": "ထည့်သွင်းထားသော ဗားရှင်း",
  "Package format": "ထုပ်ပိုးမှုပုံစံ",
  "Platform": "ပလက်ဖောင်း",
  "Build profile": "တည်ဆောက်မှုအမျိုးအစား",
  "Application updates": "အက်ပ်အပ်ဒိတ်များ",
  "You're up to date": "နောက်ဆုံးဗားရှင်းဖြစ်နေပါပြီ",
  "Update feed unavailable": "အပ်ဒိတ်ရင်းမြစ် မရရှိနိုင်ပါ",
  "Keep DistroMigrator current": "DistroMigrator ကို နောက်ဆုံးဗားရှင်းထားပါ",
  "Download update": "အပ်ဒိတ်ဒေါင်းလုဒ်ဆွဲရန်",
  "Restart now": "ယခုပြန်လည်စတင်ရန်",
  "Check for updates": "အပ်ဒိတ်စစ်ဆေးရန်",
  "Checking": "စစ်ဆေးနေသည်",
  "DistroMigrator dashboard": "DistroMigrator ဒက်ရှ်ဘုတ်",
  "Releases and support": "ထုတ်ဝေမှုများနှင့် ပံ့ပိုးမှု",
  "Releases ↗": "ထုတ်ဝေမှုများ ↗",
  "Guides ↗": "လမ်းညွှန်များ ↗",
  "Community ↗": "အသိုင်းအဝိုင်း ↗",
  "Remove application": "အက်ပ်ကို ဖယ်ရှားရန်",
  "Uninstall DistroMigrator": "DistroMigrator ကို ဖယ်ရှားရန်",
  "Opening uninstaller…": "ဖယ်ရှားရေးပရိုဂရမ် ဖွင့်နေသည်…",
  "Close this app and open the Windows uninstaller. Your exported backups and migrated applications stay on your computer.": "ဤအက်ပ်ကို ပိတ်ပြီး Windows ဖယ်ရှားရေးပရိုဂရမ်ကို ဖွင့်ပါမည်။ သင့်အရန်ဖိုင်များနှင့် အက်ပ်များသည် စက်ပေါ်တွင် ကျန်ရှိနေပါမည်။",
};

type I18nContextValue = {
  locale: Locale;
  toggleLocale: () => void;
  setLocale: (next: Locale) => void;
  t: (english: string) => string;
};

const I18nContext = createContext<I18nContextValue>({
  locale: "en",
  toggleLocale: () => {},
  setLocale: () => {},
  t: (english) => english,
});

export function I18nProvider({ children }: { children: ReactNode }) {
  const [locale, setLocaleState] = useState<Locale>(() => {
    try {
      return localStorage.getItem(STORAGE_KEY) === "my" ? "my" : "en";
    } catch {
      return "en";
    }
  });

  useEffect(() => {
    document.documentElement.lang = locale === "my" ? "my" : "en";
    try {
      localStorage.setItem(STORAGE_KEY, locale);
    } catch {
      // ignore storage failure
    }
  }, [locale]);

  const setLocale = useCallback((next: Locale) => setLocaleState(next), []);
  const toggleLocale = useCallback(() => {
    setLocaleState((cur) => (cur === "en" ? "my" : "en"));
  }, []);

  const t = useCallback(
    (english: string) => {
      if (locale === "en") return english;
      return MYANMAR_DICT[english] ?? english;
    },
    [locale],
  );

  return (
    <I18nContext.Provider value={{ locale, toggleLocale, setLocale, t }}>
      {children}
    </I18nContext.Provider>
  );
}

export function useI18n() {
  return useContext(I18nContext);
}
