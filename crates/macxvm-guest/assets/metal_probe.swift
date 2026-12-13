import Darwin
import Foundation
import Metal

func fail(_ message: String) -> Never {
    print(message)
    exit(1)
}

guard let device = MTLCreateSystemDefaultDevice() else {
    fail("METAL_DEVICE_NONE")
}

let shader = """
#include <metal_stdlib>
using namespace metal;

struct V {
    float4 pos [[position]];
    float4 color;
};

vertex V vmain(uint vid [[vertex_id]]) {
    float2 p[3] = { float2(0.0, 0.8), float2(-0.8, -0.8), float2(0.8, -0.8) };
    V v;
    v.pos = float4(p[vid], 0.0, 1.0);
    v.color = float4(1.0, 0.2, 0.2, 1.0);
    return v;
}

fragment float4 fmain(V in [[stage_in]]) {
    return in.color;
}
"""

do {
    let library = try device.makeLibrary(source: shader, options: nil)
    let descriptor = MTLRenderPipelineDescriptor()
    descriptor.vertexFunction = library.makeFunction(name: "vmain")
    descriptor.fragmentFunction = library.makeFunction(name: "fmain")
    descriptor.colorAttachments[0].pixelFormat = .bgra8Unorm
    let state = try device.makeRenderPipelineState(descriptor: descriptor)
    guard let queue = device.makeCommandQueue() else { fail("METAL_NO_QUEUE") }

    let textureDescriptor = MTLTextureDescriptor.texture2DDescriptor(
        pixelFormat: .bgra8Unorm, width: 64, height: 64, mipmapped: false)
    textureDescriptor.usage = [.renderTarget, .shaderRead]
    guard let texture = device.makeTexture(descriptor: textureDescriptor) else {
        fail("METAL_NO_TEXTURE")
    }

    let pass = MTLRenderPassDescriptor()
    pass.colorAttachments[0].texture = texture
    pass.colorAttachments[0].loadAction = .clear
    pass.colorAttachments[0].storeAction = .store
    pass.colorAttachments[0].clearColor = MTLClearColor(red: 0, green: 0, blue: 0, alpha: 1)

    guard let buffer = queue.makeCommandBuffer(),
          let encoder = buffer.makeRenderCommandEncoder(descriptor: pass) else {
        fail("METAL_NO_ENCODER")
    }
    encoder.setRenderPipelineState(state)
    encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    encoder.endEncoding()
    buffer.commit()
    buffer.waitUntilCompleted()
    if let error = buffer.error {
        fail("METAL_ERROR \(error)")
    }
    print("METAL_TRIANGLE_OK device=\(device.name)")
} catch {
    fail("METAL_ERROR \(error)")
}
