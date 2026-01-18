import grpc
import llm_bridge.model_interface_pb2 as pb2
import llm_bridge.model_interface_pb2_grpc as pb2_grpc

def run():
    print("Connecting to Metrics Stream...")
    with grpc.insecure_channel('127.0.0.1:50051') as channel:
        stub = pb2_grpc.ModelServiceStub(channel)
        
        try:
            # Request the metrics stream
            metrics_stream = stub.StreamMetrics(pb2.Empty())
            
            print("Listening for metrics (Ctrl+C to stop)...")
            for packet in metrics_stream:
                # The packet contains a list called 'metrics'
                output_parts = []
                for metric in packet.metrics:
                    # Check which type of value holds the data
                    if metric.HasField("float_val"):
                        val_str = f"{metric.float_val:.1f}"
                    else:
                        val_str = metric.string_val
                    
                    output_parts.append(f"{metric.name}: {val_str}")
                
                print(" | ".join(output_parts))
                
        except grpc.RpcError as e:
            print(f"Stream Failed: {e}")
        except KeyboardInterrupt:
            print("Stopping.")

if __name__ == '__main__':
    run()