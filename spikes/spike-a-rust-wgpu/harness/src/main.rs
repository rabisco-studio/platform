fn main() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
    for l in pollster::block_on(spike_a_harness::list(&instance)) {
        println!("{l}");
    }
}
