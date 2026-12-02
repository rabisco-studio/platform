//! Binário de desktop do spike (a). Uso:
//! spike-a [--backend all|dx12|vulkan] [--format rgba8|rgba16f] [--layers 30] [--size 4096] [--frames 600]
//!         [--scenario pan|paint|cache|both|all] [--view 1920x1080] [--dabs 200] [--mips] [--list]

use spike_a_harness::Config;

fn parse_args() -> (Config, bool) {
    let mut c = Config::default();
    let mut list = false;
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < v.len() {
        let next = v.get(i + 1).cloned().unwrap_or_default();
        match v[i].as_str() {
            "--backend" => { c.backend = next; i += 1; }
            "--format" => { c.format16 = next == "rgba16f"; i += 1; }
            "--layers" => { c.layers = next.parse().unwrap_or(30); i += 1; }
            "--size" => { c.size = next.parse().unwrap_or(4096); i += 1; }
            "--frames" => { c.frames = next.parse().unwrap_or(600); i += 1; }
            "--scenario" => { c.scenario = next; i += 1; }
            "--dabs" => { c.dabs = next.parse().unwrap_or(200); i += 1; }
            "--view" => {
                let mut it = next.split('x');
                c.view = (it.next().and_then(|x| x.parse().ok()).unwrap_or(1920), it.next().and_then(|x| x.parse().ok()).unwrap_or(1080));
                i += 1;
            }
            "--mips" => c.mips = true,
            "--list" => list = true,
            _ => {}
        }
        i += 1;
    }
    (c, list)
}

fn main() {
    let (cfg, list) = parse_args();
    if list {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        for l in pollster::block_on(spike_a_harness::list(&instance)) { println!("{l}"); }
        return;
    }
    match pollster::block_on(spike_a_harness::run(&cfg)) {
        Ok(v) => println!("{}", serde_json::to_string_pretty(&v).unwrap()),
        Err(e) => { eprintln!("ERRO: {e}"); std::process::exit(1); }
    }
}
