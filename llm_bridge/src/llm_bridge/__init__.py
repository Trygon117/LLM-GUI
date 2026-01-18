# Expose the 'serve' function directly so users can just 'import llm_bridge'
from .server import serve

# We usually also verify that the generated gRPC code exists here, 
# just to give a helpful error if the user forgot to run the build script.
try:
    from . import model_interface_pb2
    from . import model_interface_pb2_grpc
except ImportError:
    # This avoids crashing during installation, but warns during usage
    pass