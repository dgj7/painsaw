# PAINSAW
![painsaw-mswin](https://github.com/dgj7/painsaw/actions/workflows/painsaw-mswin.yml/badge.svg)

learning graphics programming with rust.

## COMPONENTS
Engine and components are as follows.

|                                                                                                Component |   Status    |                        Purpose                         |
|---------------------------------------------------------------------------------------------------------:|:-----------:|:------------------------------------------------------:|
| [![engine-mswin](https://github.com/dgj7/painsaw/actions/workflows/engine-mswin.yml/badge.svg)](/engine) | in progress |                 core engine and tools                  |                                                        |
|                   [![d1](https://github.com/dgj7/painsaw/actions/workflows/d1-mswin.yml/badge.svg)](/d1) | in progress |             show basic rendering features              |
|                   [![d2](https://github.com/dgj7/painsaw/actions/workflows/d2-mswin.yml/badge.svg)](/d2) | in progress | load/display images in various formats on screen in 2d |
|                   [![d3](https://github.com/dgj7/painsaw/actions/workflows/d3-mswin.yml/badge.svg)](/d3) | in progress |                        ui demo                         |
|                                                                                                          |   planned   |                 3d first person pewpew                 |

## History
Changes that have occurred over time on the engine, demos, and games.

| Version | Change                                                                             |
|:-------:|:-----------------------------------------------------------------------------------|
|  0.0.x  | abstractions for window, renderer, rendering api, primitives, keyboard/mouse input |
|  0.1.x  | introduce game-specific data; consolidate traits; make parameter lists consistent  |
|  0.2.x  | adds a user interface layer                                                        |
|  0.3.x  | finish spectator movement strategy implementation                                  |

## Planning
| Status | Version |                            Change                            |
|:------:|:-------:|:------------------------------------------------------------:|
|   ✔️   |  0.2.x  |                    implement ui framework                    |
|   ✔️   |  0.3.x  |      finish spectator movement strategy implementation       |
|   ✔️️   |  0.4.x  |                         3d texturing                         |
|   ❌    |    ?    |                 animations for ui, g2d, g3d                  |
|   ❌    |    ?    |                           lighting                           |
|   ❌    |    ?    |                           shadows                            |
|   ❌    |    ?    | reorganize keyboard/mouse traits into a single unified trait |
|   ❌    |    ?    |                          particles                           |
|   ❌    |    ?    |                            sounds                            |
|   ❌    |    ?    |                           physics                            |


---
