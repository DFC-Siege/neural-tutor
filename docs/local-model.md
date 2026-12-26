# Local model

`./start_development.sh local-model` runs Ollama in a container and downloads `qwen3.5:4b` (3.3 GB) the first time.

In the application, choose **Local model (Ollama)** and save. The address and model are already filled in.

## Speed

The model runs on the processor by default. To use an NVIDIA card, install the [NVIDIA Container Toolkit](https://docs.nvidia.com/datacenter/cloud-native/container-toolkit/latest/install-guide.html). The script uses it when it is installed.

Containers on macOS cannot use the graphics card. Install [Ollama](https://ollama.com/download) on the machine itself, then:

```sh
ollama pull qwen3.5:4b
./start_development.sh
```

## Other models

Name any model from the [Ollama library](https://ollama.com/library) that supports structured output, then enter the same name in the application:

```sh
./start_development.sh local-model qwen3.5:9b
```
