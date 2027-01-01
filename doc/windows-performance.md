# Compile times on Windows

`urc` against clang on one Windows machine. The numbers are not comparable with the reports of the GitHub-hosted runners in the [README](../README.md#performance): machine, operating system and workload differ.

* **Machine:** AMD Ryzen Threadripper PRO 7985WX (64 cores, 128 threads), 256 GB memory, NVMe disk, Windows 11.
* **Compilers:** `urc` 0.18.8 with the Windows target, a profile-guided build (`tools/pgo/build.sh`) trained on eleven other units of the same code base, and the installed clang-cl 23.1.7 (not known whether that is a profile-guided build). Both get the same options.
* **Workload:** the 24 units that take clang longest in one large internal C++ code base with optimization on and without debug information, and all 34 precompiled headers of the same build. The code is not public. Most units are unity files, which include many source files each; units of the same name belong to different modules.
* **Method:** each compiler uses precompiled headers of its own. Four compiles run at a time; the better of two runs counts. Peak is the largest working set of a compile.

## The 24 longest units

| Unit | clang, s | urc, s | Faster | clang CPU, s | urc CPU, s | clang peak, MB | urc peak, MB | clang object, MB | urc object, MB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `Unnamed` | 70.3 | 5.2 | 13.5× | 66.8 | 5.1 | 2,000 | 1,699 | 18.8 | 14.6 |
| `Unnamed` | 67.0 | 6.3 | 10.7× | 64.8 | 6.2 | 2,435 | 2,096 | 18.5 | 15.4 |
| `Unnamed` | 52.8 | 5.3 | 10.0× | 50.1 | 5.2 | 2,140 | 1,879 | 18.4 | 14.3 |
| `Module.FortniteEditor.10.cpp` | 50.8 | 5.3 | 9.7× | 48.2 | 5.1 | 1,979 | 1,794 | 19.0 | 16.4 |
| `Unnamed` | 48.8 | 5.3 | 9.3× | 48.2 | 5.2 | 2,053 | 1,803 | 17.8 | 15.0 |
| `Module.ControlRigEditor.2.cpp` | 43.1 | 5.2 | 8.2× | 42.6 | 5.2 | 2,106 | 1,857 | 25.9 | 20.7 |
| `Module.MetaHumanSDKEditor.cpp` | 36.7 | 5.4 | 6.8× | 36.4 | 5.2 | 2,086 | 1,779 | 24.0 | 19.6 |
| `Module.FortniteEditor.14.cpp` | 35.9 | 5.0 | 7.2× | 35.6 | 4.9 | 1,774 | 1,637 | 19.9 | 17.5 |
| `Module.DiscoveryBrowserUI.cpp` | 33.3 | 4.4 | 7.5× | 31.9 | 4.3 | 1,691 | 1,568 | 18.2 | 14.9 |
| `Module.ControlRigEditor.4.cpp` | 30.5 | 4.6 | 6.6× | 29.4 | 4.6 | 1,970 | 1,752 | 18.3 | 16.0 |
| `Module.SkelMeshModTools.cpp` | 25.6 | 4.3 | 6.0× | 24.6 | 4.2 | 1,710 | 1,548 | 24.9 | 20.1 |
| `Module.MuCOE.9.cpp` | 24.0 | 5.0 | 4.8× | 23.7 | 4.9 | 1,739 | 1,630 | 34.4 | 29.5 |
| `Module.NiagaraEditor.26.cpp` | 22.8 | 4.2 | 5.4× | 22.5 | 4.2 | 1,585 | 1,467 | 30.3 | 24.9 |
| `Module.UAFEditor.4.cpp` | 22.8 | 4.1 | 5.5× | 22.3 | 4.1 | 1,615 | 1,508 | 25.3 | 20.7 |
| `Module.HarmonixMetasound.1.cpp` | 22.4 | 4.4 | 5.1× | 22.0 | 4.4 | 1,729 | 1,420 | 56.9 | 50.2 |
| `Module.OnlineServicesEpicAccountInternal.cpp` | 21.9 | 5.0 | 4.4× | 21.6 | 5.0 | 1,601 | 1,041 | 64.7 | 47.1 |
| `Module.IKRigEditor.2.cpp` | 21.1 | 4.1 | 5.1× | 20.7 | 4.1 | 1,610 | 1,455 | 23.0 | 19.2 |
| `Module.MovieSceneTracks.1.cpp` | 19.9 | 4.6 | 4.3× | 19.7 | 4.6 | 1,373 | 1,181 | 26.2 | 21.0 |
| `Module.TextureGraphEngine.2.cpp` | 19.8 | 3.9 | 5.0× | 19.4 | 3.8 | 1,527 | 1,275 | 57.7 | 45.0 |
| `Module.Engine.15.cpp` | 19.4 | 4.0 | 4.8× | 19.0 | 4.0 | 1,533 | 1,594 | 22.5 | 19.2 |
| `Module.SparseVolumeTexture.cpp` | 18.4 | 4.1 | 4.5× | 17.9 | 4.0 | 1,778 | 1,297 | 90.0 | 74.9 |
| `Module.TextureGraphEngine.1.cpp` | 15.3 | 3.3 | 4.7× | 15.1 | 3.2 | 1,360 | 1,166 | 50.4 | 38.9 |
| `PnP.cpp` | 14.4 | 4.0 | 3.6× | 14.3 | 3.9 | 1,596 | 1,688 | 21.3 | 20.9 |
| `PnP.cpp` | 14.4 | 3.9 | 3.6× | 14.2 | 3.8 | 1,593 | 1,689 | 21.3 | 20.9 |
| **All 24** | **751.4** | **111.1** | **6.8×** | **731.3** | **109.3** | 2,435 (largest) | 2,096 (largest) | **747.8** | **617.0** |

## Precompiled headers

The twelve that take clang longest; the last row covers all 34.

| Header | clang, s | urc, s | Faster | clang CPU, s | urc CPU, s | clang peak, MB | urc peak, MB | clang PCH, MB | urc PCH, MB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `PCH.FortniteGame.h` | 44.6 | 3.5 | 12.6× | 43.7 | 3.5 | 1,803 | 928 | 284.9 | 877.3 |
| `SharedPCH.FortniteGame.Cpp23.h` | 29.0 | 2.9 | 10.1× | 28.3 | 2.9 | 1,520 | 761 | 228.4 | 716.4 |
| `PCH.UnrealEd.h` | 27.1 | 3.9 | 7.0× | 26.3 | 3.7 | 1,893 | 1,044 | 323.6 | 945.1 |
| `SharedPCH.FortniteGame.FPPrecise.Cpp23.h` | 26.9 | 2.9 | 9.2× | 26.4 | 2.8 | 1,522 | 755 | 228.4 | 716.3 |
| `PCH.Engine.h` | 26.6 | 3.5 | 7.6× | 26.1 | 3.4 | 1,771 | 936 | 300.0 | 864.7 |
| `SharedPCH.FortniteGame.NoValApi.Cpp23.h` | 22.8 | 2.8 | 8.3× | 22.5 | 2.6 | 1,526 | 755 | 228.3 | 716.3 |
| `PCH.Renderer.h` | 16.4 | 3.3 | 4.9× | 15.9 | 2.7 | 1,542 | 816 | 249.6 | 730.9 |
| `SharedPCH.UnrealEd.FPPrecise.Cpp23.h` | 15.3 | 2.3 | 6.5× | 14.5 | 2.2 | 1,123 | 661 | 195.4 | 605.9 |
| `SharedPCH.UnrealEd.Project.FPPrecise.ValApi.ValExpApi.Cpp23.h` | 14.9 | 2.3 | 6.5× | 14.7 | 2.2 | 1,084 | 662 | 195.5 | 605.9 |
| `SharedPCH.UnrealEd.Project.ValApi.ValExpApi.Cpp23.h` | 14.6 | 2.2 | 6.7× | 14.2 | 2.2 | 1,120 | 662 | 195.5 | 605.9 |
| `SharedPCH.UnrealEd.Cpp23.h` | 14.4 | 2.4 | 6.1× | 14.0 | 2.3 | 1,078 | 661 | 195.4 | 605.7 |
| `SharedPCH.UnrealEd.Project.ValExpApi.Cpp23.h` | 13.0 | 2.6 | 4.9× | 12.6 | 2.2 | 1,305 | 662 | 195.4 | 605.7 |
| **All 34** | **388.0** | **59.8** | **6.5×** | **377.8** | **56.5** | 1,893 (largest) | 1,044 (largest) | **4,735.3** | **14,871.2** |

`urc` does its work on one thread: its CPU time was never more than the elapsed time by over 1% in any of these compiles.
