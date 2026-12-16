use serde::{Deserialize, Serialize};

/*
https://jsgroth.dev/blog/posts/ps1-bare-minimum-gpu/

https://problemkaputt.de/psxspx-unpredictable-things.htm
O Write Datasize
  1F801810h-1F801813h   GPU.GP0         ?       ?       OK
  1F801814h-1F801817h   GPU.GP1         ?       ?       OK

https://psx-spx.consoledev.net/graphicsprocessingunitgpu/#gpu-io-ports-dma-channels-commands-vram

GPU Status Register
0x1f801814: GP1 (GPU status register, when read)
  0-3   TBX   Texture page X Base   (N*64)                              ;GP0(E1h).0-3
  4     TBY   Texture page Y Base 1 (N*256) (ie. 0, 256, 512 or 768)    ;GP0(E1h).4
  5-6   ABR   Semi-transparency     (0=B/2+F/2, 1=B+F, 2=B-F, 3=B+F/4)  ;GP0(E1h).5-6
  7-8   TPF   Texture page colors   (0=4bit, 1=8bit, 2=15bit, 3=Reserved)GP0(E1h).7-8
  9     DTD   Dither 24bit to 15bit (0=Off/strip LSBs, 1=Dither Enabled);GP0(E1h).9
  10    DFE   Drawing to display area (0=Prohibited, 1=Allowed)         ;GP0(E1h).10
  11    PBW   Set Mask-bit when drawing pixels (0=No, 1=Yes/Mask)       ;GP0(E6h).0
  12    PBC   Draw Pixels           (0=Always, 1=Not to Masked areas)   ;GP0(E6h).1
  13    ODE2  Interlace Field       (or, always 1 when GP1(08h).5=0)
  14    REV?  Flip screen horizontally (0=Off, 1=On, v1 only)           ;GP1(08h).7
  15    TBY2  Texture page Y Base 2 (N*512) (only for 2 MB VRAM)        ;GP0(E1h).11
  16    HDS2  Horizontal Resolution 2     (0=256/320/512/640, 1=368)    ;GP1(08h).6
  17-18 HDS   Horizontal Resolution 1     (0=256, 1=320, 2=512, 3=640)  ;GP1(08h).0-1
  19    VDS   Vertical Resolution         (0=240, 1=480, when Bit22=1)  ;GP1(08h).2
  20    NPB   Video Mode                  (0=NTSC/60Hz, 1=PAL/50Hz)     ;GP1(08h).3
  21    LBS   Display Area Color Depth    (0=15bit, 1=24bit)            ;GP1(08h).4
  22    IRS   Vertical Interlace          (0=Off, 1=On)                 ;GP1(08h).5
  23    DMSK  Display Enable              (0=Enabled, 1=Disabled)       ;GP1(03h).0
  24    IRQ   Interrupt Request (IRQ1)    (0=Off, 1=IRQ)       ;GP0(1Fh)/GP1(02h)
  25    DREQ  DMA / Data Request, meaning depends on GP1(04h) DMA Direction:
                When GP1(04h)=0 ---> Always zero (0)
                When GP1(04h)=1 ---> GP0 write FIFO not full (0=Full, 1=Not Full)
                When GP1(04h)=2 ---> Same as WFEP
                When GP1(04h)=3 ---> Same as RFFL
  26    IDLE  Ready to receive Cmd Word   (0=No, 1=Ready)  ;GP0(...) ;via GP0 write
  27    RFFL  GP0 read FIFO full          (0=No, 1=Full)   ;GP0(C0h) ;via GP0 read
  28    WFEP  GP0 write FIFO empty        (0=No, 1=Empty)  ;GP0(...) ;via GP0 write
  29-30 DMD   DMA Direction               (0=Off, 1=WFNF, 2=WFEP, 3=RFFL)    ;GP1(04h).0-1
  31    ODE   Drawing even/odd lines in interlace mode (0=Even or Vblank, 1=Odd)
*/


/*
Relate to GIfTI:

vertices, triangles = nib.load("pial.gii.gz").agg_data()

where:

vertices = np.array([
    # X  Y   Z
    [10, 20, 30], # vertex 1 (v1)
    [40, 50, 60], # vertex 2 (v2)
    [70, 20, 30], # vertex 3 (v3)
    [80, 90, 10], # vertex 4 (v4)
])

triangles = np.array([
    #v1 v2 v3
    [0, 1, 2], # triangle 1
    [1, 2, 3], # triangle 2
])

triangle_vertices = vertices[triangles[0]]

  (M, 3)
    0
   / \
  /   \
 1-----2
 \     / # kinda messed this drawing up but whatever good enough
  \   /
   \ /
    3
                   v1  v2 v3 v4
 labels = np.array([1, 1, 2, 2]) # label assigned to vertex 1, 2, 3, 4 ....

 Label    Region              Color
 1        Postcentral Gyrus   Blue
 2        Precentral Gyrus    Red
*/
#[derive(PartialEq, Clone, Copy)]
struct CommandBuffer {
    words: [u32; 12],
    received: usize,
    expected: usize,
}

#[derive(PartialEq, Clone, Copy)]
enum Gp0State {
    Idle,
    RecievingCommand(CommandBuffer),
    RecievingPolyline,
    RecievingVramData,
}

#[derive(Deserialize, Serialize)]
pub struct Gpu {
    pub gp1: u32,
}

impl Gpu {
    pub fn new() -> Self {
        Self {
            gp1: (1 << 28) | (1 << 26),
        }
    }

    pub fn write_gp0(&mut self, word: u32) {}
}
