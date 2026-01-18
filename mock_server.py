import time
import random
import llm_bridge
from llm_bridge import model_interface_pb2 as pb

class MockModel:
    def __init__(self):
        # State for the sliders
        self.temperature = 0.7
        self.use_flash_attn = False

    def get_schema(self):
        return [
            pb.ParameterDefinition(
                name="temperature",
                label="Temperature",
                widget_type="slider",
                min=0.0, max=1.0, step=0.01,
                float_value=self.temperature
            ),
            pb.ParameterDefinition(
                name="use_flash_attn",
                label="Enable Flash Attention",
                widget_type="toggle",
                bool_value=self.use_flash_attn
            ),
             pb.ParameterDefinition(
                name="system_prompt",
                label="System Prompt",
                widget_type="text",
                string_value="You are a helpful assistant."
            )
        ]

    def generate(self, prompt):
        print(f"Server: Generating with temp={self.temperature}, flash={self.use_flash_attn}")
        time.sleep(0.5)
        response = f" [Temp: {self.temperature:.2f}] I heard: '{prompt}' "
        for word in response.split(" "):
            yield word + " "
            time.sleep(0.05)

    def update_params(self, config):
        print(f"Server: Update received: {config}")
        if 'temperature' in config:
            self.temperature = config['temperature']
        if 'use_flash_attn' in config:
            self.use_flash_attn = config['use_flash_attn']

    def stream_metrics(self):
        while True:
            # FIX: We now yield MetricPacket, NOT MetricData
            yield pb.MetricPacket(metrics=[
                pb.MetricValue(name="VRAM Usage", float_val=random.uniform(4000, 8000)),
                pb.MetricValue(name="GPU Util", float_val=random.uniform(10, 90)),
                pb.MetricValue(name="Status", string_val="Thinking" if random.random() > 0.5 else "Idle")
            ])
            time.sleep(1.0)

if __name__ == "__main__":
    print("Starting Mock LLM Server on 127.0.0.1:50051...")
    llm_bridge.serve(MockModel())