pub async fn list(instance: &wgpu::Instance) -> Vec<String> {
    instance.enumerate_adapters(wgpu::Backends::all()).await.iter().map(|a| format!("{:?}", a.get_info())).collect()
}
