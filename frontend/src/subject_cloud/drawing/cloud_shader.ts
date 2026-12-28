import type { Camera } from '../interaction/camera'
import { fragmentShaderCode, vertexShaderCode } from './cloud_shader_code'
import type { DensityGrid } from './density_grid'

export type CloudShader = NonNullable<ReturnType<typeof createCloudShader>>

export function createCloudShader(repaint: () => void) {
  const canvas = document.createElement('canvas')
  const context = canvas.getContext('webgl2', { premultipliedAlpha: true, antialias: false })
  if (context === null) {
    return null
  }
  const gl = context
  let program = prepareProgram(gl)
  if (program === null) {
    return null
  }
  canvas.addEventListener('webglcontextlost', (event) => event.preventDefault())
  canvas.addEventListener('webglcontextrestored', () => {
    program = prepareProgram(gl)
    repaint()
  })

  function render(grid: DensityGrid, camera: Camera, pixelRatio: number): HTMLCanvasElement {
    const pixelShare = pixelRatio / 2
    const width = Math.max(1, Math.round(camera.size.width * pixelShare))
    const height = Math.max(1, Math.round(camera.size.height * pixelShare))
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width
      canvas.height = height
    }
    if (program === null || gl.isContextLost()) {
      return canvas
    }
    const corner = camera.toWorld({ x: 0, y: 0 })
    const { columns, rows, cells, cellSize } = grid
    gl.viewport(0, 0, width, height)
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, columns, rows, 0, gl.RGBA, gl.FLOAT, cells)
    gl.uniform1f(gl.getUniformLocation(program, 'cellSize'), cellSize * pixelShare)
    gl.uniform1f(gl.getUniformLocation(program, 'height'), height)
    gl.uniform2f(gl.getUniformLocation(program, 'worldCorner'), corner.x, corner.y)
    gl.uniform1f(gl.getUniformLocation(program, 'zoom'), camera.zoom * pixelShare)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
    return canvas
  }

  function release() {
    gl.getExtension('WEBGL_lose_context')?.loseContext()
  }

  return { render, release }
}

function prepareProgram(gl: WebGL2RenderingContext): WebGLProgram | null {
  const program = gl.createProgram()
  for (const [kind, code] of [
    [gl.VERTEX_SHADER, vertexShaderCode],
    [gl.FRAGMENT_SHADER, fragmentShaderCode],
  ] as const) {
    const shader = gl.createShader(kind)
    if (shader === null) {
      return null
    }
    gl.shaderSource(shader, code)
    gl.compileShader(shader)
    gl.attachShader(program, shader)
  }
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    return null
  }
  gl.useProgram(program)
  gl.bindTexture(gl.TEXTURE_2D, gl.createTexture())
  for (const [name, value] of [
    [gl.TEXTURE_MIN_FILTER, gl.NEAREST],
    [gl.TEXTURE_MAG_FILTER, gl.NEAREST],
    [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE],
    [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE],
  ] as const) {
    gl.texParameteri(gl.TEXTURE_2D, name, value)
  }
  return program
}
