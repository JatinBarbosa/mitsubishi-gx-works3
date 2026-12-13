<h1 align="center">Mitsubishi Gx Works3 - PLC Engineering Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat" alt="Release v1.0"></p>
​
<p align="center"><i>Mitsubishi Gx Works3 - MELSEC iQ-R programming, iQ-F configuration, ladder logic editor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mitsubishi Gx Works3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Setup Button</h2>

<p align="center">
  <a href="https://jatinbarbosa.github.io/mitsubishi-gx-works3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mitsubishi Gx Works3

Mitsubishi Gx Works3 is the Windows engineering environment for configuring, programming, and commissioning MELSEC iQ-R and iQ-F controllers, published by Mitsubishi Electric. It combines ladder, structured text, and FBD editors with hardware configuration, parameter setting, and online monitoring for Mitsubishi PLC systems.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i3 | Intel Core i5 or higher |
| RAM | 4 GB | 8 GB or more |
| Network | Ethernet port for PLC connection | Dedicated NIC for iQ-R/iQ-F link |
| Storage | 10 GB free space | 20 GB SSD free space |
| Product | USB or Ethernet cable for direct CPU connection | GX Works3 version matching CPU firmware |

## Recipes

### Recipe 1: Create a new iQ-R project
​
Start a fresh project targeting an iQ-R CPU before writing any logic.

1. Open GX Works3 and choose Project > New from the menu bar.
2. In the New Project dialog, select the Series as iQ-R and pick your CPU model from the list.
3. Set the program language (Ladder or Structured Text) and confirm the project name and location.
4. Click OK to generate the default program and parameter tree.

**Gotcha:** Selecting a CPU model that does not match the physical hardware prevents later download and forces a manual parameter rebuild.

### Recipe 2: Configure a digital I/O module

Add and address an input/output module in the hardware configuration.

1. Open the Module Configuration view under the project tree.
2. Drag the target I/O module from the module list onto the rack slot.
3. Double-click the module to open its Parameter settings and assign start XY addresses.
4. Save the configuration so the addresses propagate into the device comment table.

**Gotcha:** Overlapping XY address ranges between adjacent modules are accepted silently and cause duplicate coil assignments at runtime.

### Recipe 3: Write and compile a ladder program

Build a simple rung and verify it compiles without errors.

1. Open the program block in the Ladder editor.
2. Place a normally open contact, coil, and any required instructions from the toolbar.
3. Assign device addresses using the device entry field on each element.
4. Run Compile > Build (F4) and clear any errors shown in the Output window.

**Gotcha:** Unassigned devices default to a wildcard entry and pass compilation, but produce undefined behavior when the CPU runs the scan.

### Recipe 4: Connect online and monitor execution

Go online with the CPU and watch live device states.

1. Set the connection target under Online > Transfer Setup and pick USB or Ethernet.
2. Click Connection Test to confirm the CPU responds.
3. Choose Online > Monitor > Start Monitoring to view live rung states.
4. Use the device monitor window to watch specific addresses change per scan.

**Gotcha:** Monitoring over Ethernet can time out if the PC and CPU sit on different subnets, so verify the IP range before connecting.

### Recipe 5: Download the project to the CPU

Transfer the compiled program and parameters to the controller.

1. Confirm the PC is connected to the target CPU via Transfer Setup.
2. Select Online > Write to PLC.
3. Choose Program and Parameters in the transfer dialog and click Execute.
4. Put the CPU in STOP mode first if a full parameter write is required.

**Gotcha:** Writing parameters while the CPU is in RUN triggers a prompt, and declining it leaves the old parameters active until the next stop.

### Recipe 6: Save a project archive for handoff

Package the whole project so another engineer can open it intact.

1. Open Project > Archive > Save Project Archive.
2. Select the project and choose a destination folder and archive name.
3. Include the source files and any referenced library components in the dialog options.
4. Click Save to produce the compressed project file.

**Gotcha:** Archives created without library components fail to open correctly on a machine that lacks the same function block libraries.

## FAQ

### How do I switch a project between iQ-R and iQ-F hardware?

Open Project > Change PLC Type and select the new series and CPU model. Recheck module configuration and device addresses afterward, since the two families use different default addressing.

### Can GX Works3 open projects made in GX Works2?

GX Works3 imports GX Works2 projects through Project > Open Other Format. Conversion is one way, and some legacy instructions or special modules may need manual adjustment after import.

### Why does my program compile but fail to run on the CPU?

Mismatched CPU firmware or missing parameters from the transfer are the usual causes. Verify the firmware revision in the CPU diagnostics and re-download parameters with the CPU stopped.

### How do I back up a running CPU without touching the program?

Use Online > Read from PLC to pull the current program and parameters into a new project. This copies the live state without altering what the controller executes.

## Notes

Mitsubishi Gx Works3 and MELSEC are trademarks of Mitsubishi Electric Corporation. Screen layouts, dialog names, and transfer behavior may differ between software versions and CPU firmware revisions.

<!-- m:c74c23c955 -->

