import pathlib,sys
root=pathlib.Path(sys.argv[1]); cache=sys.argv[2]=='cache'
def sub(f,old,new):
    p=root/f; s=p.read_text(); assert s.count(old)==1,(f,old,s.count(old)); p.write_text(s.replace(old,new))
sub('crates/stunt-render/src/renderer/adapter.rs','pub(super) fn create_instance(backends: wgpu::Backends) -> wgpu::Instance {\n','''pub(super) fn create_instance(backends: wgpu::Backends) -> wgpu::Instance {
    if std::env::var_os("STUNT_NOOP").is_some() {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::NOOP;
        desc.backend_options.noop.enable = true;
        desc.backend_options.noop.device_type = Some(wgpu::DeviceType::Cpu);
        return wgpu::Instance::new(desc);
    }
''')
f='crates/stunt-render/src/scene_renderer.rs'
start='        let mut lists: Vec<&mut Vec<GpuMeshSlice>> = Vec::new();\n        let mut clips'
if cache:
    start='        // The ground stays on the device where nothing cuts it, so it leaves the stream.\n'
sub(f,start,'        let probe = std::time::Instant::now();\n'+start)
stats = ''
if cache:
    stats='''
            if let Some(c) = &streamed.ground { let s = c.stats(); eprintln!("CACHE {} {} {} {}", s.allocated, s.peak, s.resets, s.streamed); }'''
sub(f,'            streamed.buffers.write(device, queue, &streamed.stream);\n            return true;','''            streamed.buffers.write(device, queue, &streamed.stream);
            eprintln!("PROBE {}", probe.elapsed().as_nanos());'''+stats+'''
            return true;''')
