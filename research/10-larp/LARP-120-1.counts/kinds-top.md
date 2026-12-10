| # | kind (hash8) | console program name(s) | pass | ms/frame (all windows) | ms when listed | windows listed | stretches/frame |
|---|---|---|---|---|---|---|---|
| 1 | layer: DLSS frame generation |  | FG | 1.790 | 1.790 | 100 % | 1.0 |
| 2 | layer: DLSS upscaling |  | UPSCALE | 1.273 | 1.273 | 100 % | 1.0 |
| 3 | compute 6d7fe774 | sr_tracing:CS_RaytraceVBuffer_RayBinning_ShaderBinning_Mixed_WithFar | RT trace + hit shading | 0.756 | 0.798 | 95 % | 2.7 |
| 4 | layer: ray-tracing structure builds |  | RT structure builds | 0.559 | 0.559 | 100 % | 4.5 |
| 5 | list start, before a draw or dispatch |  | LIST START | 0.477 | 0.477 | 100 % | 223.9 |
| 6 | draws: vertex 7affbd5b + pixel 6318f669 | VS_PassthroughComposite + PS_CompositeNMB | POST | 0.347 | 0.352 | 99 % | 1.0 |
| 7 | draws: mesh df4b2c77 + pixel d9fcb8a4 | MS_VS_TransformTerrainNormalTint + PS_DeferredTexturedStdNC | G-BUFFER geometry | 0.304 | 0.475 | 64 % | 24.7 |
| 8 | compute f8425d3c | compute_graph_ops:CS_MatMulAlignedOperation | SIM / ANIM / ML compute | 0.277 | 0.652 | 42 % | 8.1 |
| 9 | compute 34fb51b8 | indirect_diffuse_lighting:CS_ScreenProbes_TemporalResolve_ReflectiveCaustics | GI | 0.276 | 0.280 | 98 % | 1.0 |
| 10 | compute 2dc364df | indirect_diffuse_lighting:CS_FinalGather_0_1_1_0 | GI | 0.243 | 0.282 | 86 % | 1.0 |
| 11 | draws: mesh 89a62261 + pixel 6539386a | MSNC_VS_PropFoliageSkinDeferred + PS_PropFoliageDeferredTo_GBuffer | G-BUFFER geometry | 0.203 | 0.351 | 58 % | 15.7 |
| 12 | draws: mesh adc5c689 + pixel 64ea0f34 | MS_VS_PropFoliageDeferred + PS_PropFoliageDeferredTo_GBuffer | G-BUFFER geometry | 0.201 | 0.363 | 56 % | 21.0 |
| 13 | layer: depth textures and their twins |  | LARP own layers | 0.164 | 0.220 | 75 % | 12.9 |
| 14 | draws: mesh ff2afa5e + pixel 3084ebdc | MSNC_VS_CascadeShadows_drawskinnedTexture + PS_CascadeShadows_texture | SHADOWS | 0.163 | 0.255 | 64 % | 18.6 |
| 15 | draws: mesh a6a6702e + pixel 43fc2af1 | MS_VS_TransformTerrainNormalTint + PS_DeferredTexturedStdNC | G-BUFFER geometry | 0.155 | 0.506 | 31 % | 26.9 |
| 16 | compute 87df9971 | scattering_transmittance_system:CS_Gather_Classified_19 | VOLUMETRICS / sky / fog | 0.141 | 0.617 | 23 % | 1.0 |
| 17 | draws: vertex 25ebc920 + pixel 48e74d16 | VS_TiledLighting + TL_PS_NoDir_PBR_MATERIAL_STANDARD | LIGHTING | 0.139 | 0.293 | 47 % | 1.0 |
| 18 | compute 5a51983c | indirect_light_probes:CS_IrradianceCache_ShadeVerify | GI | 0.134 | 0.184 | 73 % | 1.0 |
| 19 | draws: mesh 093c6454 + pixel 818a9a0e | MS_VS_PedTransformPreSkinD + PS_DeferredPedTexturedNC | G-BUFFER geometry | 0.132 | 0.241 | 55 % | 1.8 |
| 20 | compute a53a7977 | indirect_light_probes:CS_IrradianceCache_Shade | GI | 0.129 | 0.181 | 72 % | 2.0 |
| 21 | compute 940c2635 | indirect_diffuse_lighting:CS_FinalGather_1_1_1_0 | GI | 0.126 | 0.204 | 62 % | 1.0 |
| 22 | draws: mesh 0a2ea81c + pixel 19acd330 | MSR_VS_TransformSkinD_DetailMapsOff_NoDeform + PS_VehicleLiveryOffDetailMapsOffDeferred_NoDeform | G-BUFFER geometry | 0.126 | 0.414 | 30 % | 22.6 |
| 23 | draws: mesh 674e860f + pixel 3b8e20bf | MSR_VS_TransformSkinD + PS_VehicleLiveryOffOnlyDeferred | G-BUFFER geometry | 0.123 | 0.583 | 21 % | 2.9 |
| 24 | draws: mesh dbbc6ccc + pixel 3b8e20bf | MS_VS_TransformSkinD + PS_VehicleLiveryOffOnlyDeferred | G-BUFFER geometry | 0.121 | 0.565 | 22 % | 1.9 |
| 25 | draws: mesh fe660f2d + pixel b0e293b1 | MSNC_VS_TransformSkinD + PS_DeferredTextured | G-BUFFER geometry | 0.121 | 0.235 | 52 % | 11.7 |
| 26 | draws: mesh e448056c + pixel d7d7eef8 | MS_VS_TransformFire + PS_DeferredTexturedStdFireNC | G-BUFFER geometry | 0.114 | 1.158 | 10 % | 10.6 |
| 27 | compute f0c91b4d | tiled_lighting:CS_GenerateMaterialMasks | LIGHTING | 0.112 | 0.149 | 75 % | 1.0 |
| 28 | layer: uploads into texture objects |  | LARP own layers | 0.110 | 0.215 | 51 % | 2.7 |
| 29 | compute 5cf00dc3 | shadowmask:CS_GenerateShadowMasks_Checkerboard_NoHair | SHADOWS | 0.105 | 0.234 | 45 % | 1.0 |
| 30 | compute 2fe07814 | indirect_light_probes:CS_Primary_Shade | GI | 0.090 | 0.165 | 54 % | 2.0 |
| 31 | draws: mesh da22b2ad + pixel d4f7cbbb | MS_VS_TransformLit + PS_TexturedDeferred | G-BUFFER geometry | 0.087 | 0.304 | 29 % | 7.4 |
| 32 | draws: mesh c89489af + pixel 59b1ba49 | MS_VS_OctaSLODWind + PS_OctaSLODReZ | G-BUFFER geometry | 0.086 | 0.354 | 24 % | 12.8 |
| 33 | compute 915ed81e | scattering_transmittance_system:CS_Gather_Classified_3 | VOLUMETRICS / sky / fog | 0.084 | 0.507 | 16 % | 1.0 |
| 34 | draws: mesh b7a81f5b + pixel 43e24028 | MS_VS_TransformD + PS_DeferredTextured | G-BUFFER geometry | 0.079 | 0.192 | 41 % | 120.8 |
| 35 | compute be6ce5d8 | cascadeshadows_rendering:CS_ShadowRenderTiledCascadesCB | SHADOWS | 0.075 | 0.228 | 33 % | 1.0 |
| 36 | draws: vertex 25ebc920 + pixel 1cd9bc63 | VS_TiledLighting + TL_PS_PBR_MATERIAL_STANDARD | LIGHTING | 0.073 | 0.191 | 38 % | 1.0 |
| 37 | compute 1c4b3c05 | InstanceCulling:CS_Slod_BatchCull | CULLING / depth pyramid | 0.070 | 0.495 | 14 % | 1.0 |
| 38 | draws: mesh 903776ba + pixel 47ec4323 | MS_VS_TransformD + PS_DeferredTextured | G-BUFFER geometry | 0.066 | 0.214 | 31 % | 13.9 |
| 39 | compute 55679a05 | InstanceCulling:CS_Tree_BatchCull | CULLING / depth pyramid | 0.065 | 0.290 | 22 % | 7.8 |
| 40 | compute 776d835d | scattering_transmittance_system:CS_Gather_Classified_18 | VOLUMETRICS / sky / fog | 0.064 | 0.485 | 13 % | 1.0 |
| 41 | draws: mesh fd08d25a + pixel 11f05e25 | MSR_VS_TransformSkinD_NoDeform + PS_TexturedDeferredNoDeformation | G-BUFFER geometry | 0.063 | 0.430 | 15 % | 3.9 |
| 42 | draws: mesh f0c7efd2 + pixel 7d85c9ca | MS_VS_DepthSkin + PS_LinearDepthOpaque | DEPTH / ALPHA PREPASS | 0.062 | 0.175 | 36 % | 20.5 |
| 43 | draws: mesh 9b330a4c | MSNC_VS_CascadeShadows_drawskinnedTexture | SHADOWS | 0.062 | 0.172 | 36 % | 9.8 |
| 44 | draws: mesh 56a84ca7 + pixel 02ff1207 | MST_DS_TerrainTransform + PS_TexturedDeferred | G-BUFFER geometry | 0.061 | 0.316 | 19 % | 6.1 |
| 45 | compute fd465200 | BilateralGrid:CS_ComputeLuminanceBilateralGrid | POST | 0.060 | 0.124 | 49 % | 1.0 |
