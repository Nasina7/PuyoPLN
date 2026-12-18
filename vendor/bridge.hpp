// #include <mdcomp/enigma.hh>

#pragma once
#include <stdbool.h>
#include <stdint.h>
#include <rust/cxx.h>

bool artc42_encode(rust::Vec<unsigned char>& in, rust::String out);
bool artc42_decode(rust::String in, rust::Vec<unsigned char>& out);
bool comper_encode(rust::Vec<unsigned char>& in, rust::String out);
bool comper_decode(rust::String in, rust::Vec<unsigned char>& out);
bool comperx_encode(rust::Vec<unsigned char>& in, rust::String out);
bool comperx_decode(rust::String in, rust::Vec<unsigned char>& out);
bool enigma_encode(rust::Vec<unsigned char>& in, rust::String out);
bool enigma_decode(rust::String in, rust::Vec<unsigned char>& out);
bool kosinski_encode(rust::Vec<unsigned char>& in, rust::String out);
bool kosinski_decode(rust::String in, rust::Vec<unsigned char>& out);
bool kosplus_encode(rust::Vec<unsigned char>& in, rust::String out);
bool kosplus_decode(rust::String in, rust::Vec<unsigned char>& out);
bool lzkn1_encode(rust::Vec<unsigned char>& in, rust::String out);
bool lzkn1_decode(rust::String in, rust::Vec<unsigned char>& out);
bool nemesis_encode(rust::Vec<unsigned char>& in, rust::String out);
bool nemesis_decode(rust::String in, rust::Vec<unsigned char>& out);
bool rocket_encode(rust::Vec<unsigned char>& in, rust::String out);
bool rocket_decode(rust::String in, rust::Vec<unsigned char>& out);
bool snkrle_encode(rust::Vec<unsigned char>& in, rust::String out);
bool snkrle_decode(rust::String in, rust::Vec<unsigned char>& out);
