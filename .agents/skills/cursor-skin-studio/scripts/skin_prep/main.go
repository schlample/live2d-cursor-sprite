package main

import (
	"flag"
	"fmt"
	"image"
	"image/color"
	_ "image/jpeg"
	"image/png"
	"math"
	"os"
	"path/filepath"
	"sort"
	"strings"
)

type Config struct {
	InputDir   string
	OutputDir  string
	SingleFile string
	SingleOut  string
	TargetSize int
	Tolerance  int
	Defringe   int
	CutHoles   bool
	CheckRig   bool
	Sheet      bool
}

func main() {
	var cfg Config
	flag.StringVar(&cfg.InputDir, "in", "", "Input directory containing raw PNG/JPG assets")
	flag.StringVar(&cfg.OutputDir, "out", "", "Output directory for clean RGBA PNG assets")
	flag.StringVar(&cfg.SingleFile, "file", "", "Process a single image file instead of a directory")
	flag.StringVar(&cfg.SingleOut, "file-out", "", "Output path for -file")
	flag.IntVar(&cfg.TargetSize, "size", 1024, "Target square canvas size (0 = keep original)")
	flag.IntVar(&cfg.Tolerance, "tol", 22, "Color distance tolerance for white/solid border flood-fill (0..80)")
	flag.IntVar(&cfg.Defringe, "defringe", 2, "Anti-halo defringe passes on alpha border (0..4)")
	flag.BoolVar(&cfg.CutHoles, "cut-holes", false, "Also clear enclosed pure-white background holes (RGB>=250)")
	flag.BoolVar(&cfg.CheckRig, "check-rig", true, "Render _check_rig.png checkerboard alignment preview if core layers exist")
	flag.BoolVar(&cfg.Sheet, "sheet", true, "Render _sheet_all.png dark-checkerboard contact sheet of all processed PNGs")
	flag.Parse()

	if cfg.SingleFile != "" {
		out := cfg.SingleOut
		if out == "" {
			out = cfg.SingleFile
		}
		if err := processOne(cfg.SingleFile, out, cfg); err != nil {
			fmt.Fprintf(os.Stderr, "ERROR: %v\n", err)
			os.Exit(1)
		}
		return
	}

	if cfg.InputDir == "" || cfg.OutputDir == "" {
		fmt.Fprintf(os.Stderr, "Usage: skin_prep -in <raw_dir> -out <skin_dir> [-size 1024] [-tol 22] [-defringe 2] [-cut-holes] [-check-rig]\n")
		os.Exit(2)
	}

	if err := os.MkdirAll(cfg.OutputDir, 0755); err != nil {
		fmt.Fprintf(os.Stderr, "mkdir %s: %v\n", cfg.OutputDir, err)
		os.Exit(1)
	}

	entries, err := os.ReadDir(cfg.InputDir)
	if err != nil {
		fmt.Fprintf(os.Stderr, "readdir %s: %v\n", cfg.InputDir, err)
		os.Exit(1)
	}

	var files []string
	for _, e := range entries {
		if e.IsDir() {
			continue
		}
		ext := strings.ToLower(filepath.Ext(e.Name()))
		if ext == ".png" || ext == ".jpg" || ext == ".jpeg" {
			files = append(files, e.Name())
		}
	}
	sort.Strings(files)

	for _, name := range files {
		inPath := filepath.Join(cfg.InputDir, name)
		base := strings.TrimSuffix(name, filepath.Ext(name))
		outPath := filepath.Join(cfg.OutputDir, base+".png")
		fileCfg := cfg
		// Auto-detect enclosed pure-white background holes bounded by dark outlines,
		// skipping head_bonk / head_panic which intentionally have large pure-white cartoon eyes
		if base != "head_bonk" && base != "head_panic" {
			fileCfg.CutHoles = true
		}
		if err := processOne(inPath, outPath, fileCfg); err != nil {
			fmt.Fprintf(os.Stderr, "ERROR processing %s: %v\n", name, err)
			os.Exit(1)
		}
	}

	if cfg.CheckRig {
		if err := renderRigCheck(cfg.OutputDir); err != nil {
			fmt.Fprintf(os.Stderr, "WARN rig check: %v\n", err)
		}
	}
	if cfg.Sheet {
		if err := renderContactSheet(cfg.OutputDir); err != nil {
			fmt.Fprintf(os.Stderr, "WARN contact sheet: %v\n", err)
		}
	}
}

func loadNRGBA(path string) (*image.NRGBA, error) {
	f, err := os.Open(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	src, _, err := image.Decode(f)
	if err != nil {
		return nil, err
	}
	b := src.Bounds()
	w, h := b.Dx(), b.Dy()
	dst := image.NewNRGBA(image.Rect(0, 0, w, h))
	for y := 0; y < h; y++ {
		for x := 0; x < w; x++ {
			dst.Set(x, y, color.NRGBAModel.Convert(src.At(b.Min.X+x, b.Min.Y+y)))
		}
	}
	return dst, nil
}

func savePNG(path string, img image.Image) error {
	if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
		return err
	}
	f, err := os.Create(path)
	if err != nil {
		return err
	}
	defer f.Close()
	return png.Encode(f, img)
}

func resizeBilinear(src *image.NRGBA, dstW, dstH int) *image.NRGBA {
	sw, sh := src.Bounds().Dx(), src.Bounds().Dy()
	if sw == dstW && sh == dstH {
		return src
	}
	dst := image.NewNRGBA(image.Rect(0, 0, dstW, dstH))
	for y := 0; y < dstH; y++ {
		fy := (float64(y)+0.5)*float64(sh)/float64(dstH) - 0.5
		y0 := int(math.Floor(fy))
		y1 := y0 + 1
		wy := fy - float64(y0)
		if y0 < 0 {
			y0 = 0
		}
		if y1 >= sh {
			y1 = sh - 1
		}
		for x := 0; x < dstW; x++ {
			fx := (float64(x)+0.5)*float64(sw)/float64(dstW) - 0.5
			x0 := int(math.Floor(fx))
			x1 := x0 + 1
			wx := fx - float64(x0)
			if x0 < 0 {
				x0 = 0
			}
			if x1 >= sw {
				x1 = sw - 1
			}

			c00 := src.NRGBAAt(x0, y0)
			c10 := src.NRGBAAt(x1, y0)
			c01 := src.NRGBAAt(x0, y1)
			c11 := src.NRGBAAt(x1, y1)

			// Premultiplied interpolation avoids dark/white fringes on transparent edges
			w00 := (1 - wx) * (1 - wy)
			w10 := wx * (1 - wy)
			w01 := (1 - wx) * wy
			w11 := wx * wy

			a00, a10, a01, a11 := float64(c00.A)/255.0, float64(c10.A)/255.0, float64(c01.A)/255.0, float64(c11.A)/255.0
			a := a00*w00 + a10*w10 + a01*w01 + a11*w11
			if a <= 1e-4 {
				dst.SetNRGBA(x, y, color.NRGBA{0, 0, 0, 0})
				continue
			}
			pr := (float64(c00.R)*a00*w00 + float64(c10.R)*a10*w10 + float64(c01.R)*a01*w01 + float64(c11.R)*a11*w11) / a
			pg := (float64(c00.G)*a00*w00 + float64(c10.G)*a10*w10 + float64(c01.G)*a01*w01 + float64(c11.G)*a11*w11) / a
			pb := (float64(c00.B)*a00*w00 + float64(c10.B)*a10*w10 + float64(c01.B)*a01*w01 + float64(c11.B)*a11*w11) / a

			dst.SetNRGBA(x, y, color.NRGBA{
				R: clampByte(pr),
				G: clampByte(pg),
				B: clampByte(pb),
				A: clampByte(a * 255.0),
			})
		}
	}
	return dst
}

func clampByte(v float64) uint8 {
	if v < 0 {
		return 0
	}
	if v > 255 {
		return 255
	}
	return uint8(math.Round(v))
}

func maxDiff(r1, g1, b1, r2, g2, b2 uint8) int {
	dr := int(r1) - int(r2)
	if dr < 0 {
		dr = -dr
	}
	dg := int(g1) - int(g2)
	if dg < 0 {
		dg = -dg
	}
	db := int(b1) - int(b2)
	if db < 0 {
		db = -db
	}
	m := dr
	if dg > m {
		m = dg
	}
	if db > m {
		m = db
	}
	return m
}

func processOne(inPath, outPath string, cfg Config) error {
	img, err := loadNRGBA(inPath)
	if err != nil {
		return err
	}
	w, h := img.Bounds().Dx(), img.Bounds().Dy()
	total := w * h

	// Check existing transparency
	existingTrans := 0
	for i := 3; i < len(img.Pix); i += 4 {
		if img.Pix[i] < 16 {
			existingTrans++
		}
	}
	alreadyTransparent := float64(existingTrans)/float64(total) > 0.10

	if !alreadyTransparent {
		// Estimate background color from the 4 corners (median/average of corners)
		corners := [4]color.NRGBA{
			img.NRGBAAt(0, 0),
			img.NRGBAAt(w-1, 0),
			img.NRGBAAt(0, h-1),
			img.NRGBAAt(w-1, h-1),
		}
		var br, bg, bb int
		for _, c := range corners {
			br += int(c.R)
			bg += int(c.G)
			bb += int(c.B)
		}
		bgR, bgG, bgB := uint8(br/4), uint8(bg/4), uint8(bb/4)

		visited := make([]bool, total)
		bgMask := make([]bool, total)
		queue := make([]int, 0, (w+h)*4)

		isBgPixel := func(idx int, tol int) bool {
			off := idx * 4
			r, g, b, a := img.Pix[off], img.Pix[off+1], img.Pix[off+2], img.Pix[off+3]
			if a < 16 {
				return true
			}
			return maxDiff(r, g, b, bgR, bgG, bgB) <= tol
		}

		push := func(x, y int) {
			idx := y*w + x
			if visited[idx] {
				return
			}
			if isBgPixel(idx, cfg.Tolerance) {
				visited[idx] = true
				bgMask[idx] = true
				queue = append(queue, idx)
			}
		}

		// Seed from all 4 borders
		for x := 0; x < w; x++ {
			push(x, 0)
			push(x, h-1)
		}
		for y := 0; y < h; y++ {
			push(0, y)
			push(w-1, y)
		}

		// 4-connected BFS flood fill
		for head := 0; head < len(queue); head++ {
			idx := queue[head]
			x := idx % w
			y := idx / w
			if x > 0 {
				push(x-1, y)
			}
			if x+1 < w {
				push(x+1, y)
			}
			if y > 0 {
				push(x, y-1)
			}
			if y+1 < h {
				push(x, y+1)
			}
		}

		// Optional: clear enclosed pure-white background holes (e.g. under-arm triangles, hair loops)
		// Strict dead-white threshold (>=252, mean>=253.5, area>=140) avoids punching through small white socks/petals/highlights on white-themed characters.
		if cfg.CutHoles && bgR >= 245 && bgG >= 245 && bgB >= 245 {
			holeVis := make([]bool, total)
			for idx := 0; idx < total; idx++ {
				if bgMask[idx] || holeVis[idx] {
					continue
				}
				off := idx * 4
				if img.Pix[off] < 252 || img.Pix[off+1] < 252 || img.Pix[off+2] < 252 {
					continue
				}
				// BFS this enclosed dead-white connected component
				comp := []int{idx}
				holeVis[idx] = true
				var sumRGB int64
				borderTotal := 0
				borderDark := 0
				for hq := 0; hq < len(comp); hq++ {
					cur := comp[hq]
					coff := cur * 4
					sumRGB += int64(img.Pix[coff]) + int64(img.Pix[coff+1]) + int64(img.Pix[coff+2])
					cx, cy := cur%w, cur/w
					dirs := [4][2]int{{-1, 0}, {1, 0}, {0, -1}, {0, 1}}
					for _, d := range dirs {
						nx, ny := cx+d[0], cy+d[1]
						if nx < 0 || nx >= w || ny < 0 || ny >= h {
							continue
						}
						nidx := ny*w + nx
						if bgMask[nidx] {
							continue
						}
						noff := nidx * 4
						nr, ng, nb := img.Pix[noff], img.Pix[noff+1], img.Pix[noff+2]
						if nr >= 252 && ng >= 252 && nb >= 252 {
							if !holeVis[nidx] {
								holeVis[nidx] = true
								comp = append(comp, nidx)
							}
						} else {
							// Check border pixel (peek up to 3px outward across anti-aliased edge to detect dark anime outline)
							borderTotal++
							isDark := false
							for step := 1; step <= 3; step++ {
								nxS, nyS := cx+d[0]*step, cy+d[1]*step
								if nxS < 0 || nxS >= w || nyS < 0 || nyS >= h {
									break
								}
								sOff := (nyS*w + nxS) * 4
								lumaS := 0.299*float64(img.Pix[sOff]) + 0.587*float64(img.Pix[sOff+1]) + 0.114*float64(img.Pix[sOff+2])
								if lumaS < 145 {
									isDark = true
									break
								}
							}
							if isDark {
								borderDark++
							}
						}
					}
				}
				meanRGB := float64(sumRGB) / float64(len(comp)*3)
				if len(comp) >= 140 && meanRGB >= 253.5 && borderTotal > 0 && float64(borderDark)/float64(borderTotal) >= 0.68 {
					for _, cidx := range comp {
						bgMask[cidx] = true
					}
				}
			}
		}

		// Zero out exterior background
		for idx, isBg := range bgMask {
			if isBg {
				off := idx * 4
				img.Pix[off] = 0
				img.Pix[off+1] = 0
				img.Pix[off+2] = 0
				img.Pix[off+3] = 0
			}
		}

		// Anti-halo white matte decontamination on boundary pixels
		if bgR >= 235 && bgG >= 235 && bgB >= 235 && cfg.Defringe > 0 {
			for pass := 0; pass < cfg.Defringe; pass++ {
				type update struct {
					off        int
					r, g, b, a uint8
				}
				var updates []update
				for y := 0; y < h; y++ {
					for x := 0; x < w; x++ {
						off := (y*w + x) * 4
						a := img.Pix[off+3]
						if a == 0 {
							continue
						}
						// Check if 8-neighbor has transparent background
						nearTrans := false
						for dy := -1; dy <= 1 && !nearTrans; dy++ {
							ny := y + dy
							if ny < 0 || ny >= h {
								continue
							}
							for dx := -1; dx <= 1; dx++ {
								nx := x + dx
								if nx < 0 || nx >= w || (dx == 0 && dy == 0) {
									continue
								}
								if img.Pix[(ny*w+nx)*4+3] == 0 {
									nearTrans = true
									break
								}
							}
						}
						if !nearTrans {
							continue
						}
						r, g, b := float64(img.Pix[off]), float64(img.Pix[off+1]), float64(img.Pix[off+2])
						// Distance from pure white matte
						d := math.Max(255.0-r, math.Max(255.0-g, 255.0-b))
						// Only touch light anti-aliased fringe pixels near white background
						if d < 120 {
							// Smoothly recover alpha from white blend: dark outline blended with white -> gray
							// Estimate true alpha assuming dark/mid-tone outline behind white halo
							newA := d / 120.0
							if newA < 0.08 {
								updates = append(updates, update{off, 0, 0, 0, 0})
							} else {
								// Un-premultiply white matte: C_fg = (C_obs - (1-a)*255) / a
								fgR := (r - (1.0-newA)*255.0) / newA
								fgG := (g - (1.0-newA)*255.0) / newA
								fgB := (b - (1.0-newA)*255.0) / newA
								updates = append(updates, update{
									off: off,
									r:   clampByte(fgR),
									g:   clampByte(fgG),
									b:   clampByte(fgB),
									a:   clampByte(newA * float64(a)),
								})
							}
						}
					}
				}
				for _, u := range updates {
					img.Pix[u.off] = u.r
					img.Pix[u.off+1] = u.g
					img.Pix[u.off+2] = u.b
					img.Pix[u.off+3] = u.a
				}
			}
		}
	}

	// Clean sparse alpha < 16 artifacts
	for i := 0; i < len(img.Pix); i += 4 {
		if img.Pix[i+3] < 16 {
			img.Pix[i] = 0
			img.Pix[i+1] = 0
			img.Pix[i+2] = 0
			img.Pix[i+3] = 0
		}
	}

	if cfg.TargetSize > 0 && (w != cfg.TargetSize || h != cfg.TargetSize) {
		img = resizeBilinear(img, cfg.TargetSize, cfg.TargetSize)
		w, h = cfg.TargetSize, cfg.TargetSize
	}

	// Compute final stats
	trans := 0
	minX, minY, maxX, maxY := w, h, 0, 0
	for y := 0; y < h; y++ {
		for x := 0; x < w; x++ {
			a := img.Pix[(y*w+x)*4+3]
			if a < 16 {
				trans++
			} else if a >= 40 {
				if x < minX {
					minX = x
				}
				if y < minY {
					minY = y
				}
				if x > maxX {
					maxX = x
				}
				if y > maxY {
					maxY = y
				}
			}
		}
	}

	if err := savePNG(outPath, img); err != nil {
		return err
	}
	ratio := float64(trans) * 100.0 / float64(w*h)
	fmt.Printf("OK  %-20s -> %dx%d | transparent %.1f%% | bbox=[%d,%d..%d,%d]\n",
		filepath.Base(outPath), w, h, ratio, minX, minY, maxX, maxY)
	return nil
}

func alphaOver(dst, src *image.NRGBA) {
	w, h := dst.Bounds().Dx(), dst.Bounds().Dy()
	for y := 0; y < h; y++ {
		for x := 0; x < w; x++ {
			soff := (y*w + x) * 4
			sa := float64(src.Pix[soff+3]) / 255.0
			if sa <= 0 {
				continue
			}
			doff := soff
			da := float64(dst.Pix[doff+3]) / 255.0
			outA := sa + da*(1-sa)
			if outA <= 0 {
				continue
			}
			sr, sg, sb := float64(src.Pix[soff]), float64(src.Pix[soff+1]), float64(src.Pix[soff+2])
			dr, dg, db := float64(dst.Pix[doff]), float64(dst.Pix[doff+1]), float64(dst.Pix[doff+2])
			dst.Pix[doff] = clampByte((sr*sa + dr*da*(1-sa)) / outA)
			dst.Pix[doff+1] = clampByte((sg*sa + dg*da*(1-sa)) / outA)
			dst.Pix[doff+2] = clampByte((sb*sa + db*da*(1-sa)) / outA)
			dst.Pix[doff+3] = clampByte(outA * 255.0)
		}
	}
}

func renderRigCheck(outDir string) error {
	order := []string{"tail.png", "back_hair.png", "body.png", "head_idle.png", "bowl.png", "spoon.png"}
	var layers []*image.NRGBA
	var w, h int
	for _, f := range order {
		p := filepath.Join(outDir, f)
		if _, err := os.Stat(p); err != nil {
			continue
		}
		im, err := loadNRGBA(p)
		if err != nil {
			return err
		}
		if w == 0 {
			w, h = im.Bounds().Dx(), im.Bounds().Dy()
		}
		if im.Bounds().Dx() == w && im.Bounds().Dy() == h {
			layers = append(layers, im)
		}
	}
	if len(layers) < 2 {
		return nil
	}
	// Draw checkerboard background so white halos / misalignment stand out immediately
	canvas := image.NewNRGBA(image.Rect(0, 0, w, h))
	tile := 32
	for y := 0; y < h; y++ {
		for x := 0; x < w; x++ {
			c := color.NRGBA{46, 52, 64, 255}
			if ((x/tile)+(y/tile))%2 == 0 {
				c = color.NRGBA{59, 66, 82, 255}
			}
			canvas.SetNRGBA(x, y, c)
		}
	}
	for _, l := range layers {
		alphaOver(canvas, l)
	}
	outPath := filepath.Join(outDir, "_check_rig.png")
	if err := savePNG(outPath, canvas); err != nil {
		return err
	}
	fmt.Printf("RIG CHECK -> %s (%d layers composited on dark checkerboard)\n", outPath, len(layers))
	return nil
}

func renderContactSheet(outDir string) error {
	entries, err := os.ReadDir(outDir)
	if err != nil {
		return err
	}
	var names []string
	for _, e := range entries {
		if e.IsDir() {
			continue
		}
		n := e.Name()
		if !strings.HasSuffix(strings.ToLower(n), ".png") || strings.HasPrefix(n, "_") {
			continue
		}
		names = append(names, n)
	}
	sort.Strings(names)
	if len(names) == 0 {
		return nil
	}
	cols := 6
	rows := (len(names) + cols - 1) / cols
	cell := 256
	sheet := image.NewNRGBA(image.Rect(0, 0, cols*cell, rows*cell))
	tile := 16
	for y := 0; y < rows*cell; y++ {
		for x := 0; x < cols*cell; x++ {
			c := color.NRGBA{40, 44, 54, 255}
			if ((x/tile)+(y/tile))%2 == 0 {
				c = color.NRGBA{52, 58, 70, 255}
			}
			sheet.SetNRGBA(x, y, c)
		}
	}
	for i, n := range names {
		im, err := loadNRGBA(filepath.Join(outDir, n))
		if err != nil {
			continue
		}
		thumb := resizeBilinear(im, cell, cell)
		ox := (i % cols) * cell
		oy := (i / cols) * cell
		for y := 0; y < cell; y++ {
			for x := 0; x < cell; x++ {
				soff := (y*cell + x) * 4
				sa := float64(thumb.Pix[soff+3]) / 255.0
				if sa <= 0 {
					continue
				}
				doff := ((oy+y)*cols*cell + (ox + x)) * 4
				sr, sg, sb := float64(thumb.Pix[soff]), float64(thumb.Pix[soff+1]), float64(thumb.Pix[soff+2])
				dr, dg, db := float64(sheet.Pix[doff]), float64(sheet.Pix[doff+1]), float64(sheet.Pix[doff+2])
				sheet.Pix[doff] = clampByte(sr*sa + dr*(1-sa))
				sheet.Pix[doff+1] = clampByte(sg*sa + dg*(1-sa))
				sheet.Pix[doff+2] = clampByte(sb*sa + db*(1-sa))
				sheet.Pix[doff+3] = 255
			}
		}
	}
	outPath := filepath.Join(outDir, "_sheet_all.png")
	if err := savePNG(outPath, sheet); err != nil {
		return err
	}
	fmt.Printf("SHEET     -> %s (%d sprites, %dx%d grid)\n", outPath, len(names), cols, rows)
	return nil
}
