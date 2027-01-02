# gallery-application: acceptance journeys (feature, v8)

Each journey is observable; the cited requirements make it testable.

## J1 The owner opens the gallery in the browser

1. In the container, `scripts/build-web.sh` writes `target/gallery/web` and prints the `web ok` line
   (`GAL-001`, `GAL-027`, `GAL-024`). Without `wasm-bindgen` it exits with 1 and prints the install command
   (`GAL-028`).
2. On the Mac, `scripts/build-macos.sh web` opens `http://localhost:8000` in the browser; another computer
   cannot reach it (`GAL-021`, `GAL-025`).
3. The start page shows a tile of each page; "Build and computer" shows the Rune revision and "WebGPU" (`GAL-002`,
   `GAL-003`, `GAL-058`).
4. On the page "Plot trial", zoom into 100,000 samples, then switch to dark: the zoom stays (`GAL-004`,
   `GAL-008`). The address ends in `#plot`; open "Core charts", "Open" one chart and reload: the same chart
   stands alone (`GAL-059`, `GAL-060`).
5. Drag a Gantt bar: it stays and the text says "Accepted". Turn the switch off and drag again: the bar jumps
   back and the text says "Rejected" (`GAL-005`). Zoom, and move a task by a day, with the keyboard alone
   (`GAL-009`).
6. On the page "Video", press Play: the clip runs without sound (`GAL-006`).
7. On the page "Scenes and simulation", the notice names F-49 to F-54 (`GAL-007`).
8. Start a browser with WebGPU turned off: the overview says "CPU", and plots still work (`GAL-029`).
9. The browser's network view shows only requests for the gallery's own files (`GAL-026`).

## J2 The owner prepares the Mac and builds the application

1. `scripts/build-macos.sh` without a command prints the usage and exits with 2 (`GAL-018`).
2. `scripts/build-macos.sh check` without Rust prints `MISSING` with the install command and exits with 1;
   nothing was installed (`GAL-019`, `GAL-030`).
3. With everything present, `gallery` builds `Gallery.app` under `target/`; the container's build folders are
   unchanged (`GAL-018`, `GAL-022`).
4. Break the source and build: the last 40 log lines and the log's path are printed, exit 1 (`GAL-020`).
5. In the container, every command exits with 1 and says to use the Mac (`GAL-019`).

## J3 An agent checks every page without a window

1. `cargo test` renders every page in each theme of `theme_choice` and appearance, and the start page in each color theme, checks roles and names, and writes the PNG files
   (`GAL-011`, `GAL-013`).
2. A test reaches every page by keyboard and drags a bar with an accepting and a rejecting host (`GAL-009`,
   `GAL-012`).
3. A literal color in the gallery's source is found in review; a literal distance by `cargo xtask fitness` (`GAL-010`).
   A test measures the distances between controls on every page and finds none cut off (`GAL-064`, `GAL-065`).
4. `docs/gallery.md` has at most five steps for each way to open the gallery (`GAL-023`).

## J4 The owner records how the gallery performs and hands the file to an agent

1. On the Mac, `scripts/build-macos.sh record --standard-test` builds, plays the test in about 30 s, closes the
   gallery and prints the path of a new file under `target/gallery/recordings/`, which an agent in the
   container can read (`GAL-031`, `GAL-035`, `GAL-039`).
2. `scripts/build-macos.sh record` records free use until the window is closed; the window shows the indicator
   (`GAL-031`, `GAL-038`).
3. In the browser, turn on "Record", use some pages, turn it off and press "Save recording": the browser
   downloads the file. "Run standard test" plays the same steps as on the Mac (`GAL-032`, `GAL-035`).
4. The file begins with the start line and ends with the summary; between them are frames, samples and the
   events of J1 step 4 and 5. In a browser, `refresh_hz` is `null` (`GAL-033`, `GAL-034`).
5. End the native gallery with a forced quit: the file holds everything up to the last second. Start it with
   the path of an existing file: it exits with 1 and leaves the file unchanged. Start it with
   `--standard-test` alone: exit 2 (`GAL-031`, `GAL-036`).
6. Record for longer than 15 minutes: the last line has the reason `limit` (`GAL-037`).
7. Search a recording for the user name, the host name and the home folder: none is found; the browser's
   network view shows no request (`GAL-041`).
8. A test gives the recorder 100 drawn frames with known times on two pages, one gap of 300 ms and one skipped
   frame, and finds the expected lines, percentiles, `slow` and `fps`; `redact` replaces a path in
   a text (`GAL-040`, `GAL-041`).

## J5 The owner tries the components

1. On "Forms", place an empty order: the first invalid field has the focus. Fill it in, answer the
   check with its button: the order is placed (`GAL-044`, `GAL-046`).
2. On "Properties", change a property of both parts, select one part and undo: both have their values again
   (`GAL-046`).
3. Press Ctrl+K or Cmd+K, type "fail" and run "Show failure": "States and notices" opens and shows it (`GAL-047`).
4. On "Data grid", edit a cell: it stays. Turn "Host accepts changes" off and edit again: the cell keeps its value
   (`GAL-048`).
5. See "Sparklines", "Price chart" with its volume, "Core charts" and "Statistical charts"; on "Live chart" press
   "Start data", see the live chart move, and press "Stop data" (`GAL-049`, `GAL-054`).
6. On "Plan", fold the phase "Design" by keyboard, move "Interface" by a day with "Ask me" and accept it, and see
   the new date in "Calendar" (`GAL-050`).
7. On "Remote data grid", choose "Hold answers back", sort by another column, deliver the newest answer and then
   the oldest: the outdated one is not shown (`GAL-048`).
8. On "Documents", search for "muller" and follow a link: the page names the target and opens nothing (`GAL-051`).
9. On "Customers", hold the answers back, select two customers one after the other and deliver the answers of the
   first: they are thrown away (`GAL-044`, `GAL-052`).
10. Start the gallery again: the same data are there (`GAL-045`). Switch to dark: edges and quiet text stay readable,
   lines between areas stay quiet, and rows are as high as before (`GAL-042`, `GAL-043`, `GAL-063`).
    On "Project", the choice "Give task to" and the buttons below it stand clearly apart (`GAL-064`).
11. Type a name into a field while recording: the recording does not hold it (`GAL-053`).
12. Search for "heat", open the heatmap, hide the navigation, make the view larger twice and reset it; all by
    keyboard (`GAL-009`, `GAL-056`, `GAL-057`).

## J6 The owner compares themes and components

1. Open the gallery: the start page shows the components of rune-kit-extended first and Rune's standard components below
   (`GAL-067`, `GAL-069`). The first carry the mark "Extended", which a line under the title explains, and say what they add to
   Rune; the second carry none. Search for "extended": only marked pages are listed (`GAL-072`, `GAL-073`).
2. Choose "projectious.work" in the title bar: colors, fonts and distances change on every part at once; the zoom of a plot
   and the selected row stay (`GAL-066`). Choose Dark, then "projectious.work Deep": the darker look appears.
3. Search for "switch", open "Switches" and turn one on, by pointer and by keyboard (`GAL-067`, `GAL-068`).
4. Open "Tables": every table shows its rows (`GAL-070`). Follow a link in "Markdown": the page names the target and opens
   nothing (`GAL-071`).
5. Open `#rune-buttons` in the browser's address: the page "Buttons" is open (`GAL-068`).
6. Put the gallery beside the kitchen sink of `rune-theme-projectious`: the same standard component looks the same in both, and
   each of its standard pages is here too (`GAL-066`, `GAL-067`).

## J7 The owner tries the new pages

1. On "Board", drag a card from "To do" to "Doing": the page says "Accepted". Drag one from "To do" to "Done": it goes back and
   the page says "Refused". Press "Undo last move": the first card is back (`GAL-061`).
2. On "Pivot table", move the field "Customer" to the columns and open a number: the page says how many orders are behind it
   (`GAL-061`).
3. On "Project", move a task by some days, then open "Network" and "Capacity": both show the new dates (`GAL-062`).
4. On "Forms", "Diagrams", "Delivery charts" and "Shares and flows", open each example alone and use it by keyboard
   (`GAL-046`, `GAL-049`).
5. Go through all pages with the button for the next page: title, sentence and buttons stay at the same place, and the left edge
   does not move (`GAL-080`, `GAL-081`).
6. Open "Local data grid": switch, "Group by city" and the last event stand in one line, the settings at the right have
   headings. Every column can be seen, also on "Remote data grid" (`GAL-082`, `GAL-083`). On "Plot trial" no number lies on a line,
   bar or candle (`GAL-084`).
7. Open the list of looks, type "nord" and choose the entry: every part changes at once. Choose a family with a dark theme only:
   the choice of the appearance is disabled and says why (`GAL-074`).
8. Run `scripts/build-web.sh`: the folder holds the notices, which name every crate of the build with its license text (`GAL-079`).
   Put the folder below another path of a web server: the gallery works there (`GAL-085`).
9. On "Analytics", double-click the header of "Orders": the table fills the dashboard. Press Escape: the three panels are back as
   before (`GAL-075`).
10. On "Agent actions", choose the proposal with an unknown action: no list appears, and the page says what the agent is told.
    Choose the valid one, select the deletion and press "Approve 3 of 3": the page lists the three actions with the same values
    (`GAL-076`).
11. On "States and notices", open "Accesses" and press "End access" of "Orders 2026": it says that it is ending, and its button
    is disabled. Press "Host: fail to end": it is active again and shows the reason. End it again and press "Host: end access":
    the entry is gone (`GAL-077`).
12. On "Version history", choose "3 May, 10:45", press "Restore this version" and confirm: a new present version stands at the
    top, and "Today, 09:14" is still in the list. Choose "1 April, 11:30": the page says that its content is not kept any more
    (`GAL-078`).
13. On "Chart builder", choose "Hotel" and the kind "Map": the world shows the guests of 16 countries (`GAL-175`).

## J8 The owner changes what a page shows

1. On "State machines", change the name of a state in the text beside the drawing: the drawing follows. Delete a bracket: the last
   drawing stays, and the line below the text names the mistake and its place (`GAL-190`).
2. On "Maps", change the number of a country in the table: its color changes (`GAL-191`).
3. On "Circuits", drag a part: the text has its new place, and one undo brings both back. Do the same with Alt and an arrow key
   (`GAL-192`). Drag a part onto another one: the page says "Cannot go there" (`GAL-193`). Press the button to reset: the first
   drawing is back (`GAL-194`).
4. On "Resources", give a task to another person: the page says what changed. "Remote data grid" takes a changed cell (`GAL-195`).
5. On "TikZ", open each of the five samples and change a color in the code (`GAL-196`).
6. Select the sentence below the title of a page and copy it (`GAL-197`).

## J9 The owner tries the pages of version 1.1

1. On "Form designer", drag a field to another place, change its name and press "Undo" twice: the form is as before. Remove a field
   that has answers: the designer asks first (`GAL-200`, `GAL-201`).
2. On "Team messages", press "Let someone write": the message appears. Answer it in a thread. On "Questions and answers", vote for
   an answer. The line above says that nothing is sent (`GAL-202`).
3. On "Mailbox", open the message with the picture from outside, follow a link and send an answer: each time the page says what a host
   would do, and the browser's network view shows no request (`GAL-202`).
4. On "Marks", choose "Any content" and press "Change the text": the mark on the small tent says that its place is gone, the others
   stay (`GAL-203`).
5. On "LaTeX", press "Build", correct the wrong command and build again: the problem is gone. Change another word and build: the page
   says that the gallery has no LaTeX (`GAL-204`).
6. On "Rules", try a rule with an order: each step says what it would do (`GAL-205`).
7. On "Agent actions", send a command of a program: it is refused. Turn the access on, send a change, and approve it (`GAL-206`).

## Verification

A requirement stands at the first journey that shows it.

| Requirements | Method | Proof |
|---|---|---|
| `GAL-001`, `GAL-002`, `GAL-003`, `GAL-004`, `GAL-005`, `GAL-006`, `GAL-007`, `GAL-008`, `GAL-009`, `GAL-058`, `GAL-059`, `GAL-060`, `GAL-027`, `GAL-028`, `GAL-029`, `GAL-021`, `GAL-024`, `GAL-025`, `GAL-026` | test | journey J1 |
| `GAL-018`, `GAL-019`, `GAL-030`, `GAL-020`, `GAL-022` | test | journey J2 |
| `GAL-010`, `GAL-064`, `GAL-065`, `GAL-011`, `GAL-012`, `GAL-013`, `GAL-023` | test | journey J3 |
| `GAL-031`, `GAL-032`, `GAL-033`, `GAL-034`, `GAL-035`, `GAL-036`, `GAL-037`, `GAL-038`, `GAL-039`, `GAL-040`, `GAL-041` | test | journey J4 |
| `GAL-042`, `GAL-043`, `GAL-063`, `GAL-056`, `GAL-057`, `GAL-044`, `GAL-045`, `GAL-046`, `GAL-047`, `GAL-048`, `GAL-049`, `GAL-054`, `GAL-050`, `GAL-051`, `GAL-052`, `GAL-053` | test | journey J5 |
| `GAL-066`, `GAL-067`, `GAL-068`, `GAL-069`, `GAL-070`, `GAL-071`, `GAL-072`, `GAL-073` | test | journey J6 |
| `GAL-061`, `GAL-062`, `GAL-074`, `GAL-075`, `GAL-076`, `GAL-077`, `GAL-078`, `GAL-080`, `GAL-081`, `GAL-082`, `GAL-083`, `GAL-084`, `GAL-079`, `GAL-085`, `GAL-110`, `GAL-115`, `GAL-175`, `GAL-180`, `GAL-181`, `GAL-182`, `GAL-183`, `GAL-184` | test | journey J7 |
| `GAL-190`, `GAL-191`, `GAL-192`, `GAL-193`, `GAL-194`, `GAL-195`, `GAL-196`, `GAL-197` | test | journey J8 |
| `GAL-200`, `GAL-201`, `GAL-202`, `GAL-203`, `GAL-204`, `GAL-205`, `GAL-206` | test | journey J9 |
| `GAL-055` | test | a headless test draws a page with a `Kit` given through `test_entry` |
