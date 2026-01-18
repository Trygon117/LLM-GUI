# Python Integration Guide: Linking Your Model

## 1. Overview
The Rust GUI does not communicate with PyTorch directly. It communicates with a **Bridge Server** via gRPC. Your job is to create a **Model Wrapper** class that sits between them.

**Architecture:**
`Rust GUI` <==> `gRPC Server (server.py)` <==> **`Your Wrapper Class`** <==> `PyTorch / Hugging Face`

---

## 2. The Wrapper "Contract"
To work with the bridge, your Python class must implement four specific methods. You can name the class whatever you want (e.g., `ResearchModel`), but it must have these signatures:

### The Interface
```python
class ResearchModel:
    def __init__(self):
        # Load your weights, tokenizers, and adapters here.
        pass

    def get_schema(self) -> list[ParameterDefinition]:
        # Returns the list of sliders/toggles for the Rust UI.
        pass

    def generate(self, prompt: str) -> generator:
        # Yields tokens (strings) one by one.
        pass

    def update_params(self, config: dict):
        # Called when the user clicks "Update Model" in Rust.
        # Use this to hot-swap LoRA adapters or change temperature.
        pass

    def stream_metrics(self) -> generator:
        # Yields MetricPacket objects (VRAM, GPU util) every second.
        pass
```

## 3. Implementation Example (Hugging Face)

Create a new file called `my_model.py`. Here is a complete template using `transformers` and `torch`.

### A. Setup & Imports
You will need to import the generated protocol buffers.

```python
import torch
import time
import threading
from transformers import AutoModelForCausalLM, AutoTokenizer, TextIteratorStreamer

# Import the bridge protocols
import llm_bridge
from llm_bridge import model_interface_pb2 as pb
```

### B. The Class Implementation
This example demonstrates how to wrap a real Llama/Mistral model.

```python
class MyResearchModel:
    def __init__(self, model_id="gpt2"): # Using gpt2 just for a quick test
        print(f"Loading {model_id}...")
        self.device = "cuda" if torch.cuda.is_available() else "cpu"
        
        # 1. Load Model & Tokenizer
        self.tokenizer = AutoTokenizer.from_pretrained(model_id)
        self.model = AutoModelForCausalLM.from_pretrained(model_id).to(self.device)
        
        # 2. Set Default Hyperparameters
        self.temperature = 0.7
        self.active_adapter = "base" 
        
        print("Model Loaded!")

    # --- 1. UI CONFIGURATION ---
    def get_schema(self):
        """Defines what controls appear in the Rust Sidebar."""
        return [
            # Standard Slider
            pb.ParameterDefinition(
                name="temperature", label="Temperature", widget_type="slider",
                min=0.1, max=2.0, step=0.05, float_value=self.temperature
            ),
            # Adapter Selector (Text input for now, could be Int/Dropdown later)
            pb.ParameterDefinition(
                name="adapter_name", label="Active LoRA Adapter", widget_type="text",
                string_value=self.active_adapter
            ),
            # Toggle for your thesis logic
            pb.ParameterDefinition(
                name="use_hybrid_memory", label="Enable Hybrid Memory", widget_type="toggle",
                bool_value=True
            )
        ]

    # --- 2. GENERATION LOOP ---
    def generate(self, prompt):
        """
        Takes a prompt, runs inference, and yields tokens as strings.
        We use Hugging Face's TextIteratorStreamer for real-time streaming.
        """
        inputs = self.tokenizer([prompt], return_tensors="pt").to(self.device)
        
        # Create a streamer to catch tokens as they are generated
        streamer = TextIteratorStreamer(self.tokenizer, skip_prompt=True)
        
        # Run generation in a separate thread so we can yield from the streamer
        generation_kwargs = dict(
            **inputs, 
            streamer=streamer, 
            max_new_tokens=100,
            temperature=self.temperature,
            do_sample=True
        )
        thread = threading.Thread(target=self.model.generate, kwargs=generation_kwargs)
        thread.start()

        # Yield tokens to Rust
        for text in streamer:
            yield text

    # --- 3. HOT-SWAPPING (The Core of Your Research) ---
    def update_params(self, config):
        """
        Called when 'Update Model' is clicked.
        config is a dict like: {'temperature': 0.8, 'adapter_name': 'lora_v1'}
        """
        print(f"Updating params: {config}")
        
        if 'temperature' in config:
            self.temperature = config['temperature']
            
        if 'adapter_name' in config:
            new_adapter = config['adapter_name']
            if new_adapter != self.active_adapter:
                print(f"Switching Adapter: {self.active_adapter} -> {new_adapter}")
                # YOUR RESEARCH CODE HERE:
                # self.model.set_adapter(new_adapter)
                self.active_adapter = new_adapter

    # --- 4. TELEMETRY ---
    def stream_metrics(self):
        """Yields VRAM/Compute usage every second."""
        while True:
            metrics = []
            
            # 1. Get Real VRAM Usage (if using CUDA)
            if torch.cuda.is_available():
                mem_reserved = torch.cuda.memory_reserved(0) / 1024 / 1024 # MB
                mem_allocated = torch.cuda.memory_allocated(0) / 1024 / 1024 # MB
                
                metrics.append(pb.MetricValue(name="VRAM Reserved", float_val=mem_reserved))
                metrics.append(pb.MetricValue(name="VRAM Allocated", float_val=mem_allocated))
            
            # 2. Get Custom Research Metrics (Optional)
            # You could track cache hits, attention sparsity, etc.
            metrics.append(pb.MetricValue(name="Active Adapter", string_val=self.active_adapter))

            yield pb.MetricPacket(metrics=metrics)
            time.sleep(0.5)
```

## 4. How to Run It

Create a launcher script (e.g., `start_research.py`) that initializes your server with this class.

```python
import llm_bridge
from my_model import MyResearchModel # The class we just wrote above

if __name__ == "__main__":
    # 1. Initialize your heavy model
    print("Initializing Model...")
    model_instance = MyResearchModel()
    
    # 2. Start the gRPC server wrapping your model
    print("Starting Bridge Server...")
    llm_bridge.serve(model_instance, port=50051)
```

### Workflow
1.  Run `python start_research.py`.
    * *Wait for "Model Loaded" and "Starting Bridge Server".*
2.  Run `cargo run` in your Rust terminal.
    * *Rust will connect, fetch your schema, and show your actual controls.*