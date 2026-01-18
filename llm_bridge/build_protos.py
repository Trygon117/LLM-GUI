import grpc_tools.protoc
import fileinput

def build():
    print("Generating proto files...")
    
    # 1. Generate the files
    grpc_tools.protoc.main([
        '.',
        '-I./protos',
        '--python_out=./src/llm_bridge',
        '--grpc_python_out=./src/llm_bridge',
        './protos/model_interface.proto'
    ])
    
    # 2. Patch the import issue in the generated grpc file
    # We look for the broken absolute import and replace it with a relative package import
    grpc_file = './src/llm_bridge/model_interface_pb2_grpc.py'
    
    patched = False
    with fileinput.FileInput(grpc_file, inplace=True) as file:
        for line in file:
            if line.strip() == "import model_interface_pb2 as model__interface__pb2":
                print("from . import model_interface_pb2 as model__interface__pb2")
                patched = True
            else:
                print(line, end='')
    
    if patched:
        print("Success: Proto files generated and patched for package support.")
    else:
        print("Warning: Could not find import line to patch. Check generated file content.")

if __name__ == '__main__':
    build()