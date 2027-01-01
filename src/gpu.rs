use crate::{
    native,
    settings::{Settings, colorref_to_rgb, rgb_floats},
};
use std::{
    ffi::c_void,
    mem::size_of,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use windows::{
    Foundation::{TimeSpan, TypedEventHandler},
    Graphics::{
        Capture::*,
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
    },
    Win32::{
        Foundation::*,
        Graphics::{Direct3D::Fxc::*, Direct3D::*, Direct3D11::*, Dxgi::Common::*, Dxgi::*},
        System::WinRT::{Direct3D11::*, Graphics::Capture::*},
    },
    core::{BOOL, HRESULT, Interface, PCSTR, Result, s},
};

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Parameters {
    pub matching: [f32; 4],
    pub tone: [f32; 4],
    pub output: [f32; 4],
    pub flags: [f32; 4],
    pub cross: [f32; 4],
    pub cross_flags: [f32; 4],
    pub fill: [f32; 4],
    pub edge: [f32; 4],
    pub center: [f32; 4],
    pub marker: [f32; 4],
}
impl Parameters {
    pub fn new(
        s: &Settings,
        rotation: f32,
        width: u32,
        height: u32,
        cross_visible: bool,
        marker: Option<[f64; 2]>,
    ) -> Self {
        let f = &s.filter;
        let c = &s.crosshair;
        let out = f.output_rgb();
        let fill = rgb_floats(colorref_to_rgb(c.fill));
        let edge = rgb_floats(colorref_to_rgb(c.edge));
        let p = marker.unwrap_or([0., 0.]);
        Self {
            matching: [
                match f.source.as_str() {
                    "Yellow" => 60.,
                    "Red" => 0.,
                    _ => 290.06,
                },
                3. + f.matching as f32 * 0.47,
                0.06,
                0.025,
            ],
            tone: [
                f.background as f32 / 100.,
                1. + f.outline as f32 / 100.,
                1. + f.contrast as f32 / 100.,
                rotation,
            ],
            output: [out[0], out[1], out[2], 1.],
            flags: [0., f.boost_outlines as u8 as f32, 0., 0.],
            cross: [
                c.size as f32,
                c.stroke as f32,
                c.gap as f32,
                c.opacity as f32 / 100.,
            ],
            cross_flags: [
                c.shape as f32,
                c.outline as u8 as f32,
                c.dot as u8 as f32,
                (c.visible && cross_visible) as u8 as f32,
            ],
            fill: [fill[0], fill[1], fill[2], 1.],
            edge: [edge[0], edge[1], edge[2], 1.],
            center: [
                width as f32 * 0.5 + c.dx as f32,
                height as f32 * 0.5 + c.dy as f32,
                width as f32,
                height as f32,
            ],
            marker: [p[0] as f32, p[1] as f32, marker.is_some() as u8 as f32, 0.],
        }
    }
}

struct WindowCapture {
    owner_pid: u32,
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    item: GraphicsCaptureItem,
    device: IDirect3DDevice,
    event: Arc<native::Event>,
    closed: Arc<AtomicBool>,
    arrived: i64,
    closed_token: i64,
    size: windows::Graphics::SizeInt32,
    pub unrestricted: bool,
    default_interval: Option<i64>,
    started: std::time::Instant,
    received: bool,
}
struct Frame {
    texture: ID3D11Texture2D,
    timestamp: i64,
    skipped: u32,
    frame: Option<Direct3D11CaptureFrame>,
}
impl Drop for Frame {
    fn drop(&mut self) {
        if let Some(f) = self.frame.take() {
            let _ = f.Close();
        }
    }
}
impl WindowCapture {
    unsafe fn new(device: &ID3D11Device, hwnd: HWND) -> Result<Self> {
        let interop: IGraphicsCaptureItemInterop =
            windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = interop.CreateForWindow(hwnd)?;
        let size = item.Size()?;
        let dxgi: IDXGIDevice = device.cast()?;
        let winrt: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &winrt,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            size,
        )?;
        let event = Arc::new(native::Event::new()?);
        let signal = event.clone();
        let closed = Arc::new(AtomicBool::new(false));
        let closed_flag = closed.clone();
        let closing = event.clone();
        let arrived = pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
            signal.signal();
            Ok(())
        }))?;
        let closed_token = item.Closed(&TypedEventHandler::new(move |_, _| {
            closed_flag.store(true, Ordering::Release);
            closing.signal();
            Ok(())
        }))?;
        let session = pool.CreateCaptureSession(&item)?;
        session.SetIsCursorCaptureEnabled(false)?;
        let default_interval = session.MinUpdateInterval().ok().map(|v| v.Duration);
        // Request every update when the newer Windows capture interface is available.
        let unrestricted = session
            .SetMinUpdateInterval(TimeSpan { Duration: 0 })
            .is_ok();
        session.StartCapture()?;
        Ok(Self {
            owner_pid: native::process_id(hwnd),
            pool,
            session,
            item,
            device: winrt,
            event,
            closed,
            arrived,
            closed_token,
            size,
            unrestricted,
            default_interval,
            started: std::time::Instant::now(),
            received: false,
        })
    }
    unsafe fn next(&mut self, timeout: u32) -> Result<Option<Frame>> {
        if self.closed.load(Ordering::Acquire) {
            return Err(windows::core::Error::new(
                HRESULT(0x80000013u32 as i32),
                "The game window closed.",
            ));
        }
        let mut next = self.pool.TryGetNextFrame().ok();
        if next.is_none() {
            self.event.wait(timeout);
            next = self.pool.TryGetNextFrame().ok();
        }
        let Some(mut frame) = next else {
            if !self.received && self.started.elapsed() > std::time::Duration::from_secs(5) {
                return Err(windows::core::Error::new(
                    HRESULT(0x800705b4u32 as i32),
                    "No game-window frames arrived. Use windowed fullscreen, or turn Screen proof on.",
                ));
            }
            return Ok(None);
        };
        self.received = true;
        let mut skipped = 0;
        // Close superseded frames immediately; never retain a pool frame across Present or pacing waits.
        for _ in 0..8 {
            let Ok(newer) = self.pool.TryGetNextFrame() else {
                break;
            };
            let _ = frame.Close();
            frame = newer;
            skipped += 1;
        }
        let size = frame.ContentSize()?;
        if size.Width != self.size.Width || size.Height != self.size.Height {
            let _ = frame.Close();
            self.size = size;
            if size.Width > 0 && size.Height > 0 {
                self.pool.Recreate(
                    &self.device,
                    DirectXPixelFormat::B8G8R8A8UIntNormalized,
                    2,
                    size,
                )?;
            }
            return Ok(None);
        }
        let timestamp = frame.SystemRelativeTime()?.Duration;
        let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        let texture = access.GetInterface::<ID3D11Texture2D>()?;
        Ok(Some(Frame {
            texture,
            timestamp,
            skipped,
            frame: Some(frame),
        }))
    }
    fn discard(&self) {
        for _ in 0..8 {
            if let Ok(f) = self.pool.TryGetNextFrame() {
                let _ = f.Close();
            } else {
                break;
            }
        }
    }
}
impl Drop for WindowCapture {
    fn drop(&mut self) {
        let _ = self.pool.RemoveFrameArrived(self.arrived);
        let _ = self.item.RemoveClosed(self.closed_token);
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

pub struct Gpu {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    swap: IDXGISwapChain1,
    back: ID3D11Texture2D,
    target: ID3D11RenderTargetView,
    constants: ID3D11Buffer,
    image: Option<ID3D11Texture2D>,
    view: Option<ID3D11ShaderResourceView>,
    image_size: (u32, u32),
    duplicate: Option<IDXGIOutputDuplication>,
    window: Option<WindowCapture>,
    held: bool,
    pub tearing: bool,
    wait: Option<native::Event>,
    pub width: u32,
    pub height: u32,
    pub rotation: f32,
    pub stamp: i64,
    pub skipped: u32,
    pub adapter: String,
    pub mode: String,
    pub source: String,
    pub unrestricted: bool,
    pub default_interval: Option<i64>,
    last: Option<Parameters>,
    pub has_frame: bool,
}
impl Gpu {
    pub unsafe fn new(
        hwnd: HWND,
        width: u32,
        height: u32,
        display: Option<&str>,
        capture: Option<HWND>,
        low: bool,
    ) -> Result<Self> {
        if capture == Some(hwnd) {
            return Err(windows::core::Error::new(
                HRESULT(0x80070057u32 as i32),
                "Cannot capture the filter output.",
            ));
        }
        let factory: IDXGIFactory2 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0))?;
        let mut selected = None;
        let mut output: Option<IDXGIOutput1> = None;
        for a in 0..32 {
            let Ok(adapter) = factory.EnumAdapters1(a) else {
                break;
            };
            if display.is_none() {
                selected = Some(adapter);
                break;
            }
            for o in 0..32 {
                let Ok(out) = adapter.EnumOutputs(o) else {
                    break;
                };
                let desc = out.GetDesc()?;
                if native::text(&desc.DeviceName) == display.unwrap() {
                    selected = Some(adapter.clone());
                    output = Some(out.cast()?);
                    break;
                }
            }
            if selected.is_some() {
                break;
            }
        }
        let adapter = selected.ok_or_else(|| {
            windows::core::Error::new(
                HRESULT(0x80070490u32 as i32),
                "The selected display is unavailable.",
            )
        })?;
        let name = native::text(&adapter.GetDesc1()?.Description);
        let mut device = None;
        let mut context = None;
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            Some(&[D3D_FEATURE_LEVEL_11_0]),
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
        let device = device.unwrap();
        let context = context.unwrap();
        let mut rotation = 1.;
        let duplicate = if let Some(out) = output {
            rotation = out.GetDesc()?.Rotation.0 as f32;
            if let Ok(modern) = out.cast::<IDXGIOutput6>()
                && modern.GetDesc1()?.ColorSpace == DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020
            {
                return Err(windows::core::Error::new(
                    HRESULT(0x80070057u32 as i32),
                    "Use SDR for the color filter; Windows HDR is active.",
                ));
            }
            if capture.is_none() {
                Some(out.DuplicateOutput(&device)?)
            } else {
                None
            }
        } else {
            None
        };
        let window = if let Some(target) = capture {
            rotation = 1.;
            Some(WindowCapture::new(&device, target)?)
        } else {
            None
        };
        let unrestricted = window.as_ref().is_some_and(|w| w.unrestricted);
        let default_interval = window.as_ref().and_then(|w| w.default_interval);
        let mut supported = BOOL(0);
        if let Ok(f) = factory.cast::<IDXGIFactory5>() {
            let _ = f.CheckFeatureSupport(
                DXGI_FEATURE_PRESENT_ALLOW_TEARING,
                &mut supported as *mut _ as *mut c_void,
                size_of::<BOOL>() as u32,
            );
        }
        let mut tearing = low && supported.as_bool();
        let mut desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: width,
            Height: height,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
            Flags: if tearing {
                DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING.0 as u32
            } else {
                DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32
            },
            ..Default::default()
        };
        let swap = match factory.CreateSwapChainForHwnd(&device, hwnd, &desc, None, None) {
            Ok(s) => s,
            Err(_) if tearing => {
                tearing = false;
                desc.Flags = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32;
                factory.CreateSwapChainForHwnd(&device, hwnd, &desc, None, None)?
            }
            Err(e) => return Err(e),
        };
        let wait = if tearing {
            device.cast::<IDXGIDevice1>()?.SetMaximumFrameLatency(1)?;
            None
        } else {
            let s = swap.cast::<IDXGISwapChain2>()?;
            s.SetMaximumFrameLatency(1)?;
            let handle = s.GetFrameLatencyWaitableObject();
            if handle.is_invalid() {
                return Err(windows::core::Error::from_thread());
            }
            Some(native::Event(handle))
        };
        factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER)?;
        let back: ID3D11Texture2D = swap.GetBuffer(0)?;
        let mut target = None;
        device.CreateRenderTargetView(&back, None, Some(&mut target))?;
        let code = include_str!("filter.hlsl");
        let vs = compile(code, s!("VSMain"), s!("vs_5_0"))?;
        let ps = compile(code, s!("PSMain"), s!("ps_5_0"))?;
        let mut vertex = None;
        let mut pixel = None;
        device.CreateVertexShader(bytes(&vs), None, Some(&mut vertex))?;
        device.CreatePixelShader(bytes(&ps), None, Some(&mut pixel))?;
        let sd = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_POINT,
            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            MaxLOD: f32::MAX,
            ..Default::default()
        };
        let mut sampler = None;
        device.CreateSamplerState(&sd, Some(&mut sampler))?;
        let mut constants = None;
        device.CreateBuffer(
            &D3D11_BUFFER_DESC {
                ByteWidth: size_of::<Parameters>() as u32,
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                ..Default::default()
            },
            None,
            Some(&mut constants),
        )?;
        let vertex = vertex.unwrap();
        let pixel = pixel.unwrap();
        let sampler = sampler.unwrap();
        let constants = constants.unwrap();
        context.RSSetViewports(Some(&[D3D11_VIEWPORT {
            Width: width as f32,
            Height: height as f32,
            MaxDepth: 1.,
            ..Default::default()
        }]));
        context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        context.VSSetShader(&vertex, None);
        context.PSSetShader(&pixel, None);
        context.PSSetConstantBuffers(0, Some(&[Some(constants.clone())]));
        context.PSSetSamplers(0, Some(&[Some(sampler.clone())]));
        Ok(Self {
            device,
            context,
            swap,
            back,
            target: target.unwrap(),
            constants,
            image: None,
            view: None,
            image_size: (0, 0),
            duplicate,
            window,
            held: false,
            tearing,
            wait,
            width,
            height,
            rotation,
            stamp: 0,
            skipped: 0,
            adapter: name,
            mode: if tearing {
                "Low delay · tearing allowed".into()
            } else if low {
                "Compatible fallback · one frame".into()
            } else {
                "Compatible · one frame".into()
            },
            source: if capture.is_some() {
                "Window capture".into()
            } else if display.is_some() {
                "Desktop Duplication".into()
            } else {
                "Uploaded image".into()
            },
            unrestricted,
            default_interval,
            last: None,
            has_frame: false,
        })
    }
    unsafe fn image(&mut self, w: u32, h: u32) -> Result<()> {
        if self.image_size == (w, h) {
            return Ok(());
        }
        self.context.PSSetShaderResources(0, Some(&[None]));
        self.view = None;
        self.image = None;
        let mut image = None;
        self.device.CreateTexture2D(
            &D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                ..Default::default()
            },
            None,
            Some(&mut image),
        )?;
        let mut view = None;
        self.device
            .CreateShaderResourceView(image.as_ref().unwrap(), None, Some(&mut view))?;
        self.image = image;
        self.view = view;
        self.image_size = (w, h);
        Ok(())
    }
    pub unsafe fn capture(&mut self, timeout: u32) -> Result<bool> {
        self.skipped = 0;
        if self.window.is_some() {
            let frame = self.window.as_mut().unwrap().next(timeout)?;
            let Some(f) = frame else {
                return Ok(false);
            };
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            f.texture.GetDesc(&mut desc);
            self.image(desc.Width, desc.Height)?;
            self.context.PSSetShaderResources(0, Some(&[None]));
            self.context
                .CopyResource(self.image.as_ref().unwrap(), &f.texture);
            self.stamp = f.timestamp;
            self.skipped = f.skipped;
            self.has_frame = true;
            return Ok(true);
        }
        self.release();
        let Some(dup) = self.duplicate.as_ref() else {
            return Ok(false);
        };
        let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut resource = None;
        match dup.AcquireNextFrame(timeout, &mut info, &mut resource) {
            Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => return Ok(false),
            Err(e) => return Err(e),
            _ => {}
        }
        self.held = true;
        if info.LastPresentTime == 0 && self.has_frame {
            return Ok(false);
        }
        let texture: ID3D11Texture2D = resource.unwrap().cast()?;
        let mut d = D3D11_TEXTURE2D_DESC::default();
        texture.GetDesc(&mut d);
        self.image(d.Width, d.Height)?;
        self.context.PSSetShaderResources(0, Some(&[None]));
        self.context
            .CopyResource(self.image.as_ref().unwrap(), &texture);
        self.stamp = native::ticks_100ns(info.LastPresentTime);
        self.skipped = info.AccumulatedFrames.saturating_sub(1);
        self.has_frame = true;
        Ok(true)
    }
    fn release(&mut self) {
        if self.held {
            self.held = false;
            if let Some(d) = &self.duplicate {
                unsafe {
                    let _ = d.ReleaseFrame();
                }
            }
        }
    }
    pub fn discard(&mut self) {
        self.release();
        if let Some(w) = &self.window {
            w.discard();
        }
    }
    pub fn wait_slot(&self) -> bool {
        self.wait.as_ref().is_none_or(|e| e.wait(8))
    }
    pub unsafe fn upload(&mut self, bgra: &[u32], w: u32, h: u32) -> Result<()> {
        if bgra.len() != (w * h) as usize {
            return Err(windows::core::Error::from_hresult(HRESULT(
                0x80070057u32 as i32,
            )));
        }
        self.image(w, h)?;
        self.context.UpdateSubresource(
            self.image.as_ref().unwrap(),
            0,
            None,
            bgra.as_ptr() as *const c_void,
            w * 4,
            0,
        );
        self.has_frame = true;
        Ok(())
    }
    pub unsafe fn draw(&mut self, p: Parameters) {
        if !self.has_frame {
            return;
        }
        if self.last != Some(p) {
            self.context.UpdateSubresource(
                &self.constants,
                0,
                None,
                &p as *const _ as *const c_void,
                0,
                0,
            );
            self.last = Some(p);
        }
        self.context
            .OMSetRenderTargets(Some(&[Some(self.target.clone())]), None);
        self.context
            .PSSetShaderResources(0, Some(std::slice::from_ref(&self.view)));
        self.context.Draw(3, 0);
    }
    pub unsafe fn present(&self) -> Result<bool> {
        let flags = DXGI_PRESENT_DO_NOT_WAIT
            | if self.tearing {
                DXGI_PRESENT_ALLOW_TEARING
            } else {
                DXGI_PRESENT(0)
            };
        match self.swap.Present(0, flags) {
            h if h == DXGI_ERROR_WAS_STILL_DRAWING => Ok(false),
            h => {
                h.ok()?;
                Ok(true)
            }
        }
    }
    pub unsafe fn fixture_clear(&self, color: [f32; 4]) {
        self.context.ClearRenderTargetView(&self.target, &color);
    }
    pub unsafe fn fixture_interval(&self, duration: i64) -> Result<()> {
        let w = self
            .window
            .as_ref()
            .ok_or_else(|| windows::core::Error::from_hresult(HRESULT(0x80070057u32 as i32)))?;
        if w.owner_pid != windows::Win32::System::Threading::GetCurrentProcessId() {
            return Err(windows::core::Error::new(
                HRESULT(0x80070005u32 as i32),
                "Fixture controls require an app-owned source.",
            ));
        }
        w.session
            .SetMinUpdateInterval(TimeSpan { Duration: duration })
    }
    pub unsafe fn display_statistics(&self) -> Option<DXGI_FRAME_STATISTICS> {
        {
            let mut stats = DXGI_FRAME_STATISTICS::default();
            self.swap.GetFrameStatistics(&mut stats).ok().map(|_| stats)
        }
    }
    pub unsafe fn read_back(&self) -> Result<Vec<u32>> {
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        self.back.GetDesc(&mut desc);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        desc.MiscFlags = 0;
        let mut staging = None;
        self.device
            .CreateTexture2D(&desc, None, Some(&mut staging))?;
        let staging = staging.unwrap();
        self.context.CopyResource(&staging, &self.back);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        self.context
            .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
        let mut pixels = vec![0u32; (self.width * self.height) as usize];
        for y in 0..self.height as usize {
            std::ptr::copy_nonoverlapping(
                (map.pData as *const u8).add(y * map.RowPitch as usize) as *const u32,
                pixels.as_mut_ptr().add(y * self.width as usize),
                self.width as usize,
            );
        }
        self.context.Unmap(&staging, 0);
        Ok(pixels)
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        self.release();
        unsafe {
            self.context.ClearState();
            self.context.Flush();
        }
    }
}
unsafe fn compile(source: &str, entry: PCSTR, target: PCSTR) -> Result<ID3DBlob> {
    let mut code = None;
    let mut errors = None;
    let result = D3DCompile(
        source.as_ptr() as *const c_void,
        source.len(),
        None,
        None,
        None,
        entry,
        target,
        D3DCOMPILE_OPTIMIZATION_LEVEL3,
        0,
        &mut code,
        Some(&mut errors),
    );
    if let Err(e) = result {
        let msg = errors
            .as_ref()
            .map(|b| String::from_utf8_lossy(bytes(b)).into_owned())
            .unwrap_or_else(|| e.to_string());
        return Err(windows::core::Error::new(e.code(), msg));
    }
    Ok(code.unwrap())
}
unsafe fn bytes(blob: &ID3DBlob) -> &[u8] {
    std::slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize())
}
