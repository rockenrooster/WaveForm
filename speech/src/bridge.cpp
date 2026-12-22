// CTranslate2's Whisper behind a C interface: what faster-whisper asks of it, on the CPU, one stretch of sound at a time. An
// answer stays in the Ear until its next one; a call that fails gives null or false and says why in ear_error().

#include <memory>
#include <string>
#include <vector>

#include <ctranslate2/models/whisper.h>
#include <ctranslate2/random.h>
#include <ctranslate2/utils.h>

using namespace ctranslate2;

namespace {
  thread_local std::string wrong;

  template <typename T, typename F>
  T guarded(T failed, F f) {
    try {
      return f();
    } catch (const std::exception& e) {
      wrong = e.what();
    } catch (...) {
      wrong = "the speech library failed without saying why";
    }
    return failed;
  }

  struct Ear {
    std::shared_ptr<const models::Model> model;
    std::unique_ptr<models::WhisperReplica> replica;
    std::string text;
    std::vector<size_t> ids;
    std::vector<int64_t> pairs;
  };
}

extern "C" {
  const char* ear_error() {
    return wrong.c_str();
  }

  Ear* ear_open(const char* folder, size_t threads) {
    return guarded<Ear*>(nullptr, [&] {
      set_num_threads(threads);
      set_random_seed(0); // a passage it can only guess at is guessed the same way every time
      auto ear = std::make_unique<Ear>();
      ear->model = models::Model::load(folder, Device::CPU, 0, ComputeType::INT8);
      ear->replica = models::WhisperReplica::create_from_model(*ear->model);
      return ear.release();
    });
  }

  void ear_close(Ear* ear) {
    delete ear;
  }

  // mel: bands x frames floats, a band after the other. What the encoder makes of it: ear_forget() lets it go.
  StorageView* ear_encode(Ear* ear, const float* mel, size_t bands, size_t frames) {
    return guarded<StorageView*>(nullptr, [&] {
      StorageView features(Shape{1, static_cast<dim_t>(bands), static_cast<dim_t>(frames)}, const_cast<float*>(mel));
      return new StorageView(ear->replica->encode(std::move(features), false));
    });
  }

  void ear_forget(StorageView* sound) {
    delete sound;
  }

  // The languages it could be, "<|en|> 0.98\n" a line, the likeliest first.
  const char* ear_languages(Ear* ear, const StorageView* sound) {
    return guarded<const char*>(nullptr, [&] {
      ear->text.clear();
      for (const auto& [token, share] : ear->replica->detect_language(*sound).at(0))
        ear->text += token + " " + std::to_string(share) + "\n";
      return ear->text.c_str();
    });
  }

  // The tokens it hears after the prompt. temperature 0: a beam search of 5; above: the best of 5 samples.
  bool ear_hear(Ear* ear, const StorageView* sound, const size_t* prompt, size_t prompt_size, const int* suppress, size_t suppress_size,
                float temperature, const size_t** ids, size_t* size, float* score, float* no_speech) {
    return guarded(false, [&] {
      models::WhisperOptions options;
      options.max_length = 448;
      options.return_scores = true;
      options.return_no_speech_prob = true;
      options.max_initial_timestamp_index = 50;
      options.suppress_tokens.assign(suppress, suppress + suppress_size);
      if (temperature > 0) {
        options.beam_size = 1;
        options.num_hypotheses = 5;
        options.sampling_topk = 0;
        options.sampling_temperature = temperature;
      }
      const std::vector<std::vector<size_t>> prompts{std::vector<size_t>(prompt, prompt + prompt_size)};
      const auto results = ear->replica->generate(*sound, prompts, options);
      const auto& result = results.at(0);
      ear->ids = result.sequences_ids.at(0);
      *ids = ear->ids.data();
      *size = ear->ids.size();
      *score = result.scores.at(0);
      *no_speech = result.no_speech_prob;
      return true;
    });
  }

  // Where each token of a text is sung: pairs of (token, moment), moments 0.02 s apart.
  bool ear_align(Ear* ear, const StorageView* sound, const size_t* start, size_t start_size, const size_t* text, size_t text_size, size_t frames,
                 const int64_t** pairs, size_t* size) {
    return guarded(false, [&] {
      const std::vector<std::vector<size_t>> texts{std::vector<size_t>(text, text + text_size)};
      const auto results = ear->replica->align(*sound, std::vector<size_t>(start, start + start_size), texts, {frames}, 7);
      ear->pairs.clear();
      for (const auto& [token, moment] : results.at(0).alignments) {
        ear->pairs.push_back(token);
        ear->pairs.push_back(moment);
      }
      *pairs = ear->pairs.data();
      *size = ear->pairs.size() / 2;
      return true;
    });
  }
}
