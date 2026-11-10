import { captureNativeWindow, nativeCaptureAvailable } from "./capture/native-capture.ts";
import {
  canCaptureWindow,
  captureEncoding,
  screenshotName,
  type CaptureEncoding,
} from "./window-capture-rules.ts";

type FrameGrabber = { grabFrame(): Promise<ImageBitmap> };

type GrabberCtor = new (track: MediaStreamTrack) => FrameGrabber;

const JPEG_QUALITY = 0.9;

function isGrabberCtor(value: unknown): value is GrabberCtor {
  return typeof value === "function";
}

export function windowCaptureSupported(): boolean {
  return (
    nativeCaptureAvailable() ||
    canCaptureWindow({
      hasDisplayMedia: typeof navigator.mediaDevices?.getDisplayMedia === "function",
      coarsePointer: window.matchMedia?.("(pointer: coarse)").matches ?? false,
      userAgent: navigator.userAgent,
    })
  );
}

/* a video element when ImageCapture is missing */
async function frameFromVideo(stream: MediaStream): Promise<HTMLVideoElement> {
  const video = document.createElement("video");

  video.muted = true;
  video.playsInline = true;
  video.srcObject = stream;
  await video.play();

  if (video.videoWidth === 0) {
    await new Promise((resolve) => video.addEventListener("loadeddata", resolve, { once: true }));
  }

  return video;
}

type Frame = { source: CanvasImageSource; width: number; height: number };

async function grabFrame(stream: MediaStream): Promise<Frame> {
  const [track] = stream.getVideoTracks();
  const Grabber: unknown = Reflect.get(globalThis, "ImageCapture");

  if (track && isGrabberCtor(Grabber)) {
    const bitmap = await new Grabber(track).grabFrame();

    return { source: bitmap, width: bitmap.width, height: bitmap.height };
  }

  const video = await frameFromVideo(stream);

  return { source: video, width: video.videoWidth, height: video.videoHeight };
}

function encode(canvas: HTMLCanvasElement, type: CaptureEncoding): Promise<Blob> {
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => (blob ? resolve(blob) : reject(new Error("the screenshot could not be encoded"))),
      type,
      JPEG_QUALITY,
    );
  });
}

/* tracks stop at once, never left running */
export async function captureWindow(now: number): Promise<File> {
  if (nativeCaptureAvailable()) {
    const file = await captureNativeWindow(now);

    if (file === null) {
      throw new DOMException("the screenshot was cancelled", "AbortError");
    }

    return file;
  }

  const stream = await navigator.mediaDevices.getDisplayMedia({
    video: { displaySurface: "window" },
    audio: false,
  });
  const canvas = document.createElement("canvas");

  try {
    const frame = await grabFrame(stream);
    const context = canvas.getContext("2d");

    canvas.width = frame.width;
    canvas.height = frame.height;

    if (context === null || frame.width === 0) {
      throw new Error("the captured window had no picture");
    }

    context.drawImage(frame.source, 0, 0);

    if (frame.source instanceof ImageBitmap) {
      frame.source.close();
    }
  } finally {
    stream.getTracks().forEach((track) => track.stop());
  }

  const png = await encode(canvas, "image/png");
  const type = captureEncoding(png.size);
  const blob = type === "image/png" ? png : await encode(canvas, type);

  return new File([blob], screenshotName(now, type), { type });
}
