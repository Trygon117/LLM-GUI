import grpc
from concurrent import futures
import json
from . import model_interface_pb2
from . import model_interface_pb2_grpc

class BridgeServer(model_interface_pb2_grpc.ModelServiceServicer):
    def __init__(self, model_wrapper):
        self.model = model_wrapper

    def ChatStream(self, request_iterator, context):
        # We assume the last message in stream is the prompt for now
        # In a real app, you might handle a continuous stream of audio/text
        last_prompt = ""
        for req in request_iterator:
            last_prompt = req.prompt
        
        # Generator that yields tokens
        for token in self.model.generate(last_prompt):
            yield model_interface_pb2.ChatResponse(
                token=token, 
                is_finished=False
            )
        
        yield model_interface_pb2.ChatResponse(token="", is_finished=True)

    def UpdateConfig(self, request, context):
        try:
            config = json.loads(request.json_config)
            self.model.update_params(config)
            return model_interface_pb2.StatusResponse(success=True, message="Updated")
        except Exception as e:
            return model_interface_pb2.StatusResponse(success=False, message=str(e))
        
    def GetConfigSchema(self, request, context):
        # We expect the model_wrapper to have a method or property called 'get_schema'
        # If it doesn't, we return an empty list or a default
        if hasattr(self.model, "get_schema"):
            params = self.model.get_schema()
            # params should be a list of model_interface_pb2.ParameterDefinition objects
            return model_interface_pb2.SchemaResponse(parameters=params)
        else:
            return model_interface_pb2.SchemaResponse(parameters=[])

    def StreamMetrics(self, request, context):
        # We expect the model to have a generator called 'stream_metrics'
        if hasattr(self.model, "stream_metrics"):
            for metric in self.model.stream_metrics():
                yield metric
        else:
            # If model doesn't support metrics, just close the stream
            return

def serve(model_wrapper, port=50051):
    server = grpc.server(futures.ThreadPoolExecutor(max_workers=10))
    model_interface_pb2_grpc.add_ModelServiceServicer_to_server(
        BridgeServer(model_wrapper), server
    )
    server.add_insecure_port(f'127.0.0.1:{port}')
    print(f"Bridge running on port {port}...")
    server.start()
    server.wait_for_termination()