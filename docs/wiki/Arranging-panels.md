# Create and arrange panels

[[Deutsche Fassung|Panels]]

[[This guide|First-steps]] shows you how to create your very first panel. Here you find everything else.

![The parts of a panel](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/20-panel-parts.png)

1. **Arrow:** go to the parent folder
2. **Title bar:** drag it to move the panel, double-click it to collapse the panel
3. **Line:** collapse the panel, it then becomes a plus for expanding
4. **X:** hide the panel, nothing is deleted
5. **Corner:** drag it to change the size

## Create a pinned list

It collects files, folders and programs from everywhere. The originals stay where they are. Only what comes from the desktop [[disappears there|Tidy-desktop]].

1. In the **Overview**, click **Pinned list**.
2. Enter a name and click **Save**.
3. Drag files, folders or programs from Windows Explorer into the new panel.

![Name of the pinned list](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/21-pinned-name.png)

To take an item out again, click it and press `Delete`. The original is kept. What came from the desktop is back there afterwards.

## Create a panel for the Recycle Bin

1. In the **Overview**, right-click in the list of panels.
2. Choose **New Recycle Bin panel**.

![Right-click in the overview](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/22-overview-menu.png)

Whatever you drag into this panel goes to the Recycle Bin. Right-click a file to open the Windows menu and restore it.

## Arrange panels in a grid

One click puts all visible panels in columns, with the same width and the same gap.

1. In the **Overview**, click **Arrange panels** beside **Your panels**.
2. Choose what the grid should look like. The suggested values are fine for a start.
3. Click **Arrange**. The page stays open, so you can try other values right away.

![The page Arrange panels](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/26-arrange.png)

| Field | What it does |
|---|---|
| Fold all panels | only the titles stay visible, otherwise open panels keep their height |
| Gap in pixels | space between the panels and to the edge, with 0 they touch each other |
| Panel width in pixels | applies to all panels |
| Number of columns | **As many as needed** begins a new column when one is full |
| Order | the panels are placed below each other or beside each other |
| Starting corner | the grid begins in this corner of the screen |
| Keep the grid | new panels join in, others move up |

![Arranged panels on the desktop](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/27-arranged.png)

With **Keep the grid**, you can simply drag a panel to another place. It takes the nearest cell, and the others move up.

When you open a panel with a click, the ones below it in its column move down. When you collapse it, they return to their places. If there is no room left at the bottom, they are covered.

If you do not like the result, click **Bring back the places from before** on the same page.

Good to know:

- Every panel stays on its screen.
- Panels with a locked position are arranged, too. The lock only protects them from being moved with the mouse.
- There is a faster way: right-click the icon beside the clock and choose **Arrange panels**. This uses the saved values.

## Snap panels together

When you drag a panel close to the edge of the screen or to another panel, it jumps exactly to that edge. Hold `Alt` while dragging to place it freely. As long as you keep the grid, the grid decides.

Panels that lie directly below each other like this make room for each other: when you open the upper one with a click, the lower ones move down. When you collapse it, they return. If there is no room left at the bottom, they are covered.

If a panel should always cover the ones below, open its [[Panel settings|Panel-settings]], go to **Behavior** and set **Snapped panels below** to **Are covered when it opens**.

## Several screens

The program remembers the places of your panels for each arrangement of screens. When you connect your laptop again, they are where they were before.

## Fit the size to the contents

1. Double-click the corner at the bottom right. The width adjusts.
2. Double-click it once more. Now the height adjusts.

## Collapse

Click the line at the top right, or double-click the title bar. Only the title bar stays. Do the same to expand the panel again.

![A collapsed panel](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/23-collapsed.png)

## Expand with the mouse and keep open

A collapsed panel can open by itself as soon as the mouse is over it. To do this, switch on **Expand on mouse hover**. You find it in the [[Panel settings|Panel-settings]] under **Behavior**.

| What you do | What happens |
|---|---|
| move the mouse over it | the panel opens in front of the others and closes when you leave it |
| click the title bar | it stays open and in front, even when you move over other panels |
| click the title bar again | it closes |
| click the title bar of another panel | the other one stays open, the first one closes |
| hold `Ctrl` and click the title bar | both stay open, for example to drag files from one to the other |
| double-click the empty desktop | all panels that you clicked close |

A click on files, on the desktop or in another program closes nothing. After a restart, these panels are collapsed again.

To switch off the double-click on the desktop, go to [[General]] and switch off **Double-click on the empty desktop folds opened panels**.

## Hide and show

1. Open the **Overview**.
2. In the line of the panel, click the switch under **Visible**.

![Switch in the overview](https://raw.githubusercontent.com/MadGapun/OpenDesktop/madgapun/docs/images/guide/en/24-visibility.png)

For several panels at once, hold `Ctrl`, click their lines and then click **Show selected** or **Hide selected**. **Toggle panels** on the left hides all panels together and shows them again.

## Lock the position

1. Right-click in the panel and choose **Panel settings**.
2. Click **Behavior**.
3. Set **Move panel** to **Lock position and size**.
4. Click **Save**.

## Remove a panel

1. In the **Overview**, right-click the panel.
2. Choose **Remove panel**. It disappears right away, without a question.

The folder and all files are kept. The program creates a [[backup|Restoring-backups]] first, so you can bring the panel back.
