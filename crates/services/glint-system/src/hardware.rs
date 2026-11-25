// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! CPU, memory, GPU, battery, network, storage, temperatures, processes.
//! TODO(port): OLD/src-tauri/src/providers/system.rs, hardware, sensors and
//! processes providers (polled while a view shows them).

#[derive(Clone, Debug)]
pub struct Snapshot {
    /// 0..1.
    pub cpu: f32,
    pub cpu_name: &'static str,
    pub cpu_temp: Option<f32>,
    pub memory_used_gb: f32,
    pub memory_total_gb: f32,
    pub gpu: f32,
    pub gpu_name: &'static str,
    pub battery: Option<Battery>,
    pub net_down_kbps: f32,
    pub net_up_kbps: f32,
    pub disks: Vec<Disk>,
}

#[derive(Clone, Debug)]
pub struct Battery {
    pub level: f32,
    pub charging: bool,
    pub minutes_left: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Disk {
    pub name: &'static str,
    pub used_gb: f32,
    pub total_gb: f32,
}

#[derive(Clone, Debug)]
pub struct Process {
    pub name: &'static str,
    pub cpu: f32,
    pub memory_mb: f32,
}

pub fn snapshot() -> Snapshot {
    Snapshot {
        cpu: 0.23,
        cpu_name: "AMD Ryzen 5 5600X",
        cpu_temp: Some(52.0),
        memory_used_gb: 11.4,
        memory_total_gb: 32.0,
        gpu: 0.08,
        gpu_name: "AMD Radeon RX 6650 XT",
        battery: Some(Battery {
            level: 0.82,
            charging: false,
            minutes_left: Some(214),
        }),
        net_down_kbps: 1840.0,
        net_up_kbps: 96.0,
        disks: vec![
            Disk {
                name: "C:",
                used_gb: 312.0,
                total_gb: 931.0,
            },
            Disk {
                name: "D:",
                used_gb: 1210.0,
                total_gb: 1863.0,
            },
        ],
    }
}

pub fn top_processes() -> Vec<Process> {
    vec![
        Process {
            name: "brave.exe",
            cpu: 0.07,
            memory_mb: 1830.0,
        },
        Process {
            name: "Code.exe",
            cpu: 0.04,
            memory_mb: 1210.0,
        },
        Process {
            name: "Discord.exe",
            cpu: 0.02,
            memory_mb: 640.0,
        },
        Process {
            name: "glint-dock.exe",
            cpu: 0.01,
            memory_mb: 92.0,
        },
        Process {
            name: "Spotify.exe",
            cpu: 0.01,
            memory_mb: 310.0,
        },
    ]
}
