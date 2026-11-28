<h1 align="center">Aida64 Engineer 7 - Hardware Diagnostics and Benchmark Suite on Windows 10/11</h1>

<p align="center"><i>This page documents sensor monitoring, CPU and memory benchmarks, and report generation in Aida64 Engineer 7. It is written for system administrators, overclockers, and hardware technicians who validate stability and verify overclock results.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1668b0?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Aida64 Engineer 7 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://synna65.github.io/aida64-engineer-7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Aida64 Engineer 7 combines low-level hardware enumeration, real-time sensor telemetry, and synthetic benchmark suites in a single Windows binary. The Engineer edition adds scripting, external logging, and report automation not present in the consumer build.

### What It Does

Enumerates CPU, memory, storage, chipset, and PCI devices through direct hardware access, then reads motherboard and GPU sensors for live voltage, temperature, fan, and power data. Benchmark modules measure integer, floating-point, memory bandwidth, and cache latency to confirm tuning changes.

### Who It Is For

System integrators, overclockers, and IT administrators who need reproducible stress data and auditable hardware reports. The external logging and scheduled report features target unattended validation runs rather than casual monitoring.

### What Ships in the Build

The installer deploys the main GUI executable, the AIDA64 command-line helper, a hardware database, and a set of report templates. Sensor logging and external applications are launched as separate processes from the main UI.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (x64) | Windows 11 23H2 (x64) |
| CPU | Dual-core 1.6 GHz, SSE2 | Quad-core 3.0 GHz or higher |
| RAM | 2 GB | 8 GB or more |
| GPU or display | DirectX 9 adapter, 1024x768 | DirectX 12 adapter, 1920x1080 |
| Storage | 250 MB free | 500 MB free on SSD |
| Sensor access | Standard user for read-only sensors | Administrator for kernel driver and MSR access |

## Key Features

* **Live Sensor Grid** , polls motherboard, CPU, GPU, and drive sensors at a configurable interval and renders them in a resizable OSD or tray panel.
* **Stability Test Suite** , runs sustained CPU, FPU, cache, and memory stress loops with per-thread load control and watchdog abort.
* **Memory Benchmark** , measures read, write, copy, and latency across the cache hierarchy and main memory.
* **Report Generator** , exports full hardware inventory to HTML, MHTML, plain text, CSV, or XML for archival and audit.
* **External Logging** , streams sensor values to CSV or to a TCP endpoint for ingestion by monitoring stacks.
* **Page-Fault and DMI Inspection** , reads SMBIOS and SPD tables to confirm memory part numbers, timings, and slot population.
* **Scheduled Benchmarks** , triggers benchmark or report jobs from the command line or Task Scheduler without opening the GUI.

## Configuration

| Path | Purpose |
|---|---|
| `%APPDATA%\FinalWire\AIDA64` | Per-user settings, window layout, and benchmark history |
| `%LOCALAPPDATA%\FinalWire\AIDA64\Logs` | Sensor logs and stress-test output files |
| `%PROGRAMDATA%\FinalWire\AIDA64` | Machine-wide hardware database cache and shared report templates |
| `%PROGRAMDATA%\FinalWire\AIDA64\Reports` | Default destination for scheduled HTML and CSV reports |
| `%LOCALAPPDATA%\FinalWire\AIDA64\External` | Config for external applications launched from the toolbar |

| Setting | Default | Notes |
|---|---|---|
| Sensor polling interval | 1000 ms | Lower to 250 ms for short overclock validation runs |
| Stress test duration | Unlimited | Set a fixed duration for repeatable stability passes |
| Log format | CSV | Switch to TCP stream for live ingestion |
| Auto-start with Windows | Disabled | Enable via Preferences, General |
| Update check | On launch | Change to manual to freeze a validated build |
| Report template | Default HTML | Custom templates drop into the Reports folder |
| Elevation prompt | On sensor access | Disable only if kernel driver is preinstalled |

## Mode Comparison

| Mode | Sensor Coverage | Benchmark Depth | Report Output | Best For |
|---|---|---|---|---|
| Standard (user) | Motherboard and GPU sensors | Full suite | Full | Quick overclock checks |
| Elevated (admin) | Adds MSR, SPD, and DMI access | Full suite | Full | Deep hardware audit |
| External logging | Polled at set interval | Disabled | CSV or TCP only | Long soak tests |
| Command-line batch | Per flag selection | Selected modules | HTML, CSV, XML | Scheduled validation |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open Preferences | Ctrl+P |
| Start or stop sensor logging | Ctrl+L |
| Begin selected benchmark | F5 |
| Stop running benchmark | Shift+F5 |
| Generate full report | Ctrl+R |
| Copy current sensor row | Ctrl+C |
| Toggle OSD panel | Ctrl+O |
| Open stress test module | Ctrl+T |
| Refresh hardware enumeration | F9 |
| Export current view to clipboard | Ctrl+Shift+C |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `/R` | `report.html` | Generate a full hardware report to the given path |
| `/CSV` | `path` | Export sensor readings to CSV |
| `/AUDIT` | none | Run hardware audit and write a summary file |
| `/SILENT` | none | Suppress GUI and progress dialogs |
| `/BENCH` | `cpu|memory` | Run a selected benchmark module |
| `/STRESS` | `minutes` | Run the stability test for a fixed duration |
| `/LOG` | `tcp:host:port` | Stream sensor data to a TCP endpoint |
| `/EXITCODE` | none | Return a numeric status when the job completes |

```bash
aida64.exe /SILENT /BENCH memory /R C:\Reports\bench.html /EXITCODE
```

| Exit Code | Meaning |
|---|---|
| 0 | Job completed successfully |
| 1 | Invalid argument or missing path |
| 2 | Hardware access denied (elevation required) |
| 3 | Benchmark aborted by watchdog |
| 4 | Report write failure |

## Troubleshooting

### Sensors Show Zero or N/A

Live readings are blank or frozen despite the system running under load.

1. Relaunch Aida64 Engineer 7 with administrator rights so the kernel driver loads.
2. Open Preferences and confirm the sensor provider for your chipset is enabled.
3. If a VM or hypervisor is detected, enable hardware sensor passthrough.
4. Update the motherboard chipset driver, then re-enumerate with F9.

### Stability Test Stops Early

The stress loop terminates before the configured duration.

1. Check the log in `%LOCALAPPDATA%\FinalWire\AIDA64\Logs` for watchdog entries.
2. Raise thermal or voltage limits if the abort was thermal.
3. Disable aggressive power limits in BIOS, then rerun.
4. Reduce thread count per the log's failing worker.

### Report Export Fails

The HTML or CSV export returns an error or an empty file.

1. Verify write access to the chosen destination folder.
2. Confirm the template path in Preferences points to an existing file.
3. Close any file handle another process holds on the target path.
4. Retry with a short local path without spaces.

### External Logging Drops Connection

TCP streaming stalls or reconnects under long soak tests.

1. Confirm firewall rules allow outbound traffic on the configured port.
2. Increase the socket timeout in the logging config.
3. Check receiver-side buffer sizes for overflow.
4. Fall back to CSV logging and ingest after the run.

## FAQ

### Does the sensor driver require a reboot after installation?

The kernel driver loads on first elevated launch and does not require a reboot in most cases. If sensors remain unavailable, a reboot forces driver reinitialization.

### Can benchmarks run headless on a server core install?

Yes, provided the required runtime libraries are present. Use `/SILENT` with the batch flags and read the exit code for status.

### How do I keep a stable benchmark baseline across driver updates?

Export the report to a versioned folder, record the build number, and compare CSV sensor logs rather than the HTML summary for fine-grained deltas.

## Notes

Aida64 Engineer 7 is a product of FinalWire Ltd. Windows and DirectX are trademarks of Microsoft Corporation. Hardware vendor names referenced in sensor and report output remain the property of their respective owners.