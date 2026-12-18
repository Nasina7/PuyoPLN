#include <fstream>
#include <boost/interprocess/streams/bufferstream.hpp>
#include <boost/asio.hpp>
#include <sstream>
#include "bridge.hpp"

using namespace boost::interprocess;
using namespace std;

#include <mdcomp/artc42.hh>
#include <mdcomp/comper.hh>
#include <mdcomp/comperx.hh>
#include <mdcomp/enigma.hh>
#include <mdcomp/kosinski.hh>
#include <mdcomp/kosplus.hh>
#include <mdcomp/lzkn1.hh>
#include <mdcomp/nemesis.hh>
#include <mdcomp/rocket.hh>
#include <mdcomp/snkrle.hh>

#define GEN_BINDING(format) \
    bool format##_encode(rust::Vec<unsigned char>& in, rust::String out) { \
        bufferstream input_stream(reinterpret_cast<char*>(in.data()), in.capacity()); \
        ofstream output; \
\
        output.open(out.c_str()); \
\
        return format::encode(input_stream, output); \
    } \
    bool format##_decode(rust::String in, rust::Vec<unsigned char>& out) { \
        ifstream input;\
        stringstream output;\
\
        input.open(in.c_str());\
\
        if (format::decode(input, output)) {\
            string bytes = output.str();\
            const char* data = bytes.data();\
            size_t size = bytes.size();\
\
            for (int i = 0; i < size; ++i) {\
                out.push_back(data[i]);\
            }\
\
            return true;\
        } else {\
            return false;\
        }\
    }

GEN_BINDING(artc42)
GEN_BINDING(comper)
GEN_BINDING(comperx)
GEN_BINDING(enigma)
GEN_BINDING(kosinski)
GEN_BINDING(kosplus)
GEN_BINDING(lzkn1)
GEN_BINDING(nemesis)
GEN_BINDING(rocket)
GEN_BINDING(snkrle)


