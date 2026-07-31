use newbie_discord_webhook::discord_models::EditMessage;
use chrono::Utc;
use sys_info::{cpu_num, cpu_speed, hostname, os_release, os_type, proc_total, DiskInfo, LoadAvg, MemInfo};

pub fn sys_info_embed<'a>(message: &'a mut EditMessage, load_avg: &LoadAvg, mem_info:  &MemInfo, dsk_info: &DiskInfo) -> &'a mut EditMessage {
    message
        .embed(|mem| {
            mem.title("Memory Info")
                .field("Total", human_readable(mem_info.total).as_str(), true)
                .field(
                    "Used",
                    human_readable(mem_info.total - mem_info.free).as_str(),
                    true,
                )
                .field("Free", human_readable(mem_info.free).as_str(), true)
                .field(
                    "Buff/Cache",
                    human_readable(mem_info.buffers + mem_info.cached).as_str(),
                    true,
                )
                .field(
                    "Swap Total",
                    human_readable(mem_info.swap_total).as_str(),
                    true,
                )
                .field(
                    "Swap Free",
                    human_readable(mem_info.swap_free).as_str(),
                    true,
                )
        })
        .embed(|dsk| {
            dsk.title("Disk Usage")
                .field("Total", human_readable(dsk_info.total).as_str(), true)
                .field(
                    "Used",
                    human_readable(dsk_info.total - dsk_info.free).as_str(),
                    true,
                )
                .field("Free", human_readable(dsk_info.free).as_str(), true)
        })
        .embed(|metric| {
            metric
                .title("Metrics")
                .field(
                    "Load Average",
                    format!("{:.2}, {:.2}, {:.2}", load_avg.one, load_avg.five, load_avg.fifteen).as_str(),
                    true,
                )
                .field(
                    "Process Count",
                    proc_total().unwrap().to_string().as_str(),
                    true,
                )
                .field("CPU Count", cpu_num().unwrap().to_string().as_str(), true)
                .field("OS Release", os_release().unwrap().as_str(), true)
                .field("OS Type", os_type().unwrap().as_str(), true)
                .field(
                    "CPU Speed",
                    format!("{}Mhz", cpu_speed().unwrap()).as_str(),
                    true,
                )
                .field("Hostname", hostname().unwrap().as_str(), true)
                .timestamp(Utc::now().to_rfc3339().as_str())
        })
}

pub fn human_readable(bytes: u64) -> String {
    let size = 1024f64;
    let megabytes = bytes as f64 / size;
    if megabytes <= size {
        return format!("{:.2}MiB", megabytes);
    }

    let gigabytes = megabytes / size;
    if gigabytes <= size {
        return format!("{:.2}GiB", gigabytes);
    }

    let terabytes = gigabytes / size;
    format!("{:.2}TiB", terabytes)
}
