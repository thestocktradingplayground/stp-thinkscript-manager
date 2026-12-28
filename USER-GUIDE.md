# STP ThinkScript Manager — User Guide

## What Is This Program?

STP ThinkScript Manager is a free tool that lets you see, search, and save all of your ThinkScript code from thinkorswim. It finds your scripts automatically and puts them all in one easy place.

You can use it to:
- **See** all your studies, strategies, custom columns, and scanner filters
- **Search** for any script by name
- **Read** the code with colored text that makes it easy to understand
- **Save** any script as a file to your computer
- **Save all** your scripts at once as a ZIP file

## How to Start the Program

Double-click the **STP ThinkScript Manager** shortcut on your Desktop.

Or go to this folder and double-click **tsm.exe**:
```
C:\TheScanner\tsm\src-tauri\target\release\tsm.exe
```

The program will open and load all your scripts automatically.

## What You Will See

The program has four main areas:

```
+-------------------+------------------------+------------------+
|                   |                        |                  |
|   Script List     |     Code Viewer        |  Script Details  |
|   (left side)     |     (middle)           |  (right side)    |
|                   |                        |                  |
|   Click a name    |   Shows the code       |  Shows the name, |
|   to view it      |   for the script       |  type, and other |
|                   |   you picked           |  information     |
+-------------------+------------------------+------------------+
```

### The Top Bar

- **STP ThinkScript Manager** — the name of the program
- **Script count** — how many scripts were found (like "1861 scripts")

### The Buttons

- **Scan TOS** — looks at your thinkorswim folder again to find any new or changed scripts
- **Export** — saves one script as a file (you pick where to save it)
- **Export All ZIP** — saves ALL your scripts into one ZIP file
- **Search box** — type a name to find a script fast

### The Filter Tabs

Right below the buttons you will see tabs:

- **All** — shows every script
- **Studies** — shows only studies (the green ones)
- **Strategies** — shows only strategies (the blue ones)
- **Columns** — shows only custom watchlist columns (the orange ones)
- **Scans** — shows only Stock Hacker scanner filters (the red ones)

Click any tab to filter the list.

## How to View a Script

1. Find the script you want in the list on the left
2. Click on it
3. The code shows up in the middle area
4. The details show up on the right side

You can also use the **Search box** to type part of the name. The list will filter as you type.

## How to Save One Script

1. Click on the script you want to save
2. Click the **Export** button
3. A folder picker will open — choose where you want to save the file
4. The program creates a `.ts` file that you can share or keep as a backup

The file name will look like this:
- `EV_TIM_IGNITE_StrategySTRATEGY.ts`
- `STP_Confluence_Score_StudySTUDY.ts`

## How to Save All Scripts

1. Click the **Export All ZIP** button
2. A save dialog will open — pick where to save and what to name the ZIP file
3. Click Save
4. All your scripts get packed into one ZIP file, organized in folders:
   - `Studies/` — all your studies
   - `Strategies/` — all your strategies
   - `Columns/` — all your custom columns
   - `Scans/` — all your Stock Hacker scans

This is great for making a backup of everything.

## The Code Viewer Tabs

When you have a script selected, you can click these tabs above the code:

- **Source** — shows the ThinkScript code
- **Versions** — shows information about the script version
- **Dependencies** — shows what other scripts or built-in functions the code uses

## What Types of Scripts Does It Find?

| Type | What It Is | Where It Comes From | Color |
|------|-----------|---------------------|-------|
| Study | A chart indicator | Main TOS cache | Green |
| Strategy | A trading strategy with buy/sell rules | Main TOS cache | Blue |
| Column | A custom watchlist column | Custom quotes cache | Orange |
| Scan | A Stock Hacker scanner filter | Workspace files | Red |

## Important Things to Know

- **This program only reads your scripts.** It never changes or deletes anything in thinkorswim.
- **Your scripts stay on your computer.** Nothing is sent to the internet.
- **No account needed.** No sign-up, no password, no payment.
- **thinkorswim does not need to be open** for this program to work. Your scripts are saved on your computer in a cache file.
- **To put a script into thinkorswim**, you need to export it from this program first, then import the `.ts` file into thinkorswim yourself (thinkScript IDE → Import).

## Keyboard Tips

- **Scroll** the script list with your mouse wheel
- **Ctrl+A** selects all text in the search box
- **Click** anywhere in the code to place your cursor there

## If Something Goes Wrong

**No scripts showing up?**
- Make sure thinkorswim has been installed and opened at least once on this computer
- Click **Scan TOS** to try loading again

**Export not working?**
- Make sure you clicked on a script first
- Make sure the folder you picked exists
- If a file with the same name already exists, it will tell you

**Program won't open?**
- Make sure you are using Windows 10 or Windows 11
- The program needs WebView2 (usually already installed on modern Windows)

## About

**STP ThinkScript Manager — Free Community Edition**
Version 0.1.0
By Tim Martin — The Stock Trading Playground

This is a free tool. No payment required. No data collected.
