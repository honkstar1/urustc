# libs/asio/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| any_completion_executor.test | RUN | 0.599887 | 3.320542 | 2.992048 | 0.001993 | 0.002473 | 0.002763 |
| any_completion_executor_select.test | RUN | 0.617556 | 3.270563 | 3.019689 | 0.002652 | 0.002266 | 0.002575 |
| any_completion_handler.test | RUN | 0.612513 | 2.988595 | 2.619777 | 0.002040 | 0.001800 | 0.001923 |
| any_completion_handler_select.test | RUN | 0.639630 | 3.116904 | 2.792069 | 0.002068 | 0.002014 | 0.001842 |
| any_io_executor.test | RUN | 0.616955 | 3.438843 | 3.219839 | 0.002344 | 0.006334 | 0.002377 |
| any_io_executor_select.test | RUN | 0.628024 | 3.484289 | 3.231610 | 0.002055 | 0.001850 | 0.002563 |
| append.test | RUN | 0.525773 | 2.825428 | 2.382372 | 0.001873 | 0.001847 | 0.001768 |
| append_select.test | RUN | 0.546254 | 2.920531 | 2.333273 | 0.001824 | 0.001862 | 0.001805 |
| as_tuple.test | RUN | 0.721546 | 3.273658 | 3.355452 | 0.001910 | 0.001769 | 0.002084 |
| as_tuple_select.test | RUN | 0.736711 | 3.269552 | 3.349342 | 0.001806 | 0.001632 | 0.001845 |
| associated_allocator.test | LINK | 0.151993 | 0.264046 | 0.344374 | — | — | — |
| associated_allocator_select.test | LINK | 0.154480 | 0.263031 | 0.359756 | — | — | — |
| associated_cancellation_slot.test | LINK | 0.163275 | 0.282387 | 0.381638 | — | — | — |
| associated_cancellation_slot_select.test | LINK | 0.161228 | 0.285252 | 0.390005 | — | — | — |
| associated_executor.test | LINK | 0.236852 | 0.484235 | 0.612220 | — | — | — |
| associated_executor_select.test | LINK | 0.234573 | 0.497663 | 0.653556 | — | — | — |
| associated_immediate_executor.test | LINK | 0.214996 | 0.487252 | 0.597186 | — | — | — |
| associated_immediate_executor_select.test | LINK | 0.213765 | 0.492010 | 0.562385 | — | — | — |
| associator.test | LINK | 0.122487 | 0.231298 | 0.301895 | — | — | — |
| associator_select.test | LINK | 0.122638 | 0.237792 | 0.292357 | — | — | — |
| awaitable.test | LINK | 0.127373 | 0.231622 | 0.280002 | — | — | — |
| awaitable_select.test | LINK | 0.128899 | 0.229337 | 0.271462 | — | — | — |
| basic_datagram_socket.test | LINK | 0.357913 | 0.732016 | 1.086529 | — | — | — |
| basic_datagram_socket_select.test | LINK | 0.350811 | 0.746012 | 1.115633 | — | — | — |
| basic_deadline_timer.test | LINK | 0.422767 | 0.861172 | 1.254588 | — | — | — |
| basic_deadline_timer_select.test | LINK | 0.437786 | 0.881974 | 1.286474 | — | — | — |
| basic_file.test | LINK | 0.120078 | 0.232533 | 0.300839 | — | — | — |
| basic_file_select.test | LINK | 0.118151 | 0.239082 | 0.294771 | — | — | — |
| basic_random_access_file.test | LINK | 0.124272 | 0.226239 | 0.293762 | — | — | — |
| basic_random_access_file_select.test | LINK | 0.122943 | 0.225492 | 0.290441 | — | — | — |
| basic_raw_socket.test | LINK | 0.354351 | 0.725969 | 1.109696 | — | — | — |
| basic_raw_socket_select.test | LINK | 0.364252 | 0.746699 | 1.137121 | — | — | — |
| basic_readable_pipe.test | LINK | 0.344531 | 0.683539 | 0.984326 | — | — | — |
| basic_readable_pipe_select.test | LINK | 0.361887 | 0.728667 | 1.171377 | — | — | — |
| basic_seq_packet_socket.test | LINK | 0.350404 | 0.731810 | 1.063416 | — | — | — |
| basic_seq_packet_socket_select.test | LINK | 0.361766 | 0.749403 | 1.091043 | — | — | — |
| basic_signal_set.test | LINK | 0.333104 | 0.674357 | 0.843402 | — | — | — |
| basic_signal_set_select.test | LINK | 0.354064 | 0.739113 | 1.055893 | — | — | — |
| basic_socket_acceptor.test | LINK | 0.361120 | 0.751175 | 1.082469 | — | — | — |
| basic_socket_acceptor_select.test | LINK | 0.359492 | 0.782304 | 1.123156 | — | — | — |
| basic_stream_file.test | LINK | 0.122971 | 0.230389 | 0.283664 | — | — | — |
| basic_stream_file_select.test | LINK | 0.126991 | 0.236408 | 0.286347 | — | — | — |
| basic_stream_socket.test | LINK | 0.371440 | 0.759209 | 1.077102 | — | — | — |
| basic_stream_socket_select.test | LINK | 0.369116 | 0.781819 | 1.118633 | — | — | — |
| basic_streambuf.test | LINK | 0.180292 | 0.348498 | 0.406415 | — | — | — |
| basic_streambuf_select.test | LINK | 0.188978 | 0.352675 | 0.402684 | — | — | — |
| basic_waitable_timer.test | LINK | 0.336642 | 0.711220 | 1.011272 | — | — | — |
| basic_waitable_timer_select.test | LINK | 0.344352 | 0.736150 | 1.036011 | — | — | — |
| basic_writable_pipe.test | LINK | 0.346508 | 0.732279 | 0.936417 | — | — | — |
| basic_writable_pipe_select.test | LINK | 0.362586 | 0.777855 | 1.152742 | — | — | — |
| bind_allocator.test | RUN | 0.585076 | 2.817690 | 2.634135 | 0.002174 | 0.002136 | 0.002312 |
| bind_allocator_select.test | RUN | 0.608101 | 2.860315 | 2.582296 | 0.002012 | 0.001956 | 0.002222 |
| bind_cancellation_slot.test | RUN | 0.591214 | 2.854795 | 2.647603 | 0.001258 | 0.001626 | 0.001563 |
| bind_cancellation_slot_select.test | RUN | 0.609545 | 2.886095 | 2.580356 | 0.001649 | 0.001562 | 0.001519 |
| bind_executor.test | RUN | 0.422621 | 2.161713 | 1.724015 | 0.002179 | 0.002401 | 0.002228 |
| bind_executor_select.test | RUN | 0.430612 | 2.151377 | 1.740617 | 0.001876 | 0.002074 | 0.002065 |
| bind_immediate_executor.test | RUN | 0.284249 | 1.639621 | 1.112063 | 0.001343 | 0.001467 | 0.001435 |
| bind_immediate_executor_select.test | RUN | 0.300549 | 1.647401 | 1.202798 | 0.001340 | 0.001569 | 0.001506 |
| buffer.test | RUN | 0.184443 | 0.688108 | 0.645709 | 0.001399 | 0.001466 | 0.001490 |
| buffer_select.test | RUN | 0.187356 | 0.692474 | 0.634003 | 0.001397 | 0.001424 | 0.001386 |
| buffer_registration.test | LINK | 0.152966 | 0.355663 | 0.377586 | — | — | — |
| buffer_registration_select.test | LINK | 0.156019 | 0.354971 | 0.374733 | — | — | — |
| buffered_read_stream.test | RUN | 0.661241 | 4.194134 | 3.866554 | 0.001749 | 0.002470 | 0.002380 |
| buffered_read_stream_select.test | RUN | 0.666974 | 4.321121 | 3.721622 | 0.001740 | 0.002248 | 0.002336 |
| buffered_stream.test | RUN | 0.832658 | 6.860818 | 6.548001 | 0.002222 | 0.002402 | 0.002522 |
| buffered_stream_select.test | RUN | 0.950488 | 6.889929 | 6.362652 | 0.002244 | 0.002394 | 0.002359 |
| buffered_write_stream.test | RUN | 1.119679 | 6.055206 | 5.711345 | 0.002194 | 0.002362 | 0.002190 |
| buffered_write_stream_select.test | RUN | 1.086018 | 6.157945 | 5.507771 | 0.002335 | 0.002222 | 0.002036 |
| buffers_iterator.test | RUN | 0.269953 | 0.557672 | 0.858972 | 0.001691 | 0.001724 | 0.001756 |
| buffers_iterator_select.test | RUN | 0.256795 | 0.560390 | 0.857196 | 0.001674 | 0.001857 | 0.001706 |
| cancel_after.test | RUN | 0.846870 | 4.609698 | 4.118288 | 0.003711 | 0.004248 | 0.004392 |
| cancel_after_select.test | RUN | 0.887421 | 4.568571 | 4.021307 | 0.004064 | 0.004526 | 0.003997 |
| cancel_at.test | RUN | 0.766112 | 4.242891 | 4.020222 | 0.003490 | 0.003763 | 0.004184 |
| cancel_at_select.test | RUN | 0.735675 | 4.154304 | 3.930413 | 0.003241 | 0.003746 | 0.003798 |
| cancellation_signal.test | LINK | 0.108707 | 0.204044 | 0.249867 | — | — | — |
| cancellation_signal_select.test | LINK | 0.109986 | 0.212609 | 0.248481 | — | — | — |
| cancellation_state.test | LINK | 0.108169 | 0.213458 | 0.355501 | — | — | — |
| cancellation_state_select.test | LINK | 0.153252 | 0.214534 | 0.363456 | — | — | — |
| cancellation_type.test | LINK | 0.114202 | 0.170323 | 0.290987 | — | — | — |
| cancellation_type_select.test | LINK | 0.118393 | 0.169796 | 0.291865 | — | — | — |
| co_composed.test | RUN | 0.121584 | 0.190477 | 0.295842 | 0.001672 | 0.001537 | 0.001600 |
| co_composed_select.test | RUN | 0.121800 | 0.210828 | 0.292237 | 0.001744 | 0.001600 | 0.001395 |
| co_spawn.test | LINK | 0.120093 | 0.237092 | 0.291293 | — | — | — |
| co_spawn_select.test | LINK | 0.119662 | 0.237194 | 0.295670 | — | — | — |
| completion_condition.test | LINK | 0.156194 | 0.366566 | 0.394512 | — | — | — |
| completion_condition_select.test | LINK | 0.147220 | 0.372084 | 0.388408 | — | — | — |
| compose.test | RUN | 0.684103 | 3.513018 | 3.299821 | 0.002334 | 0.002428 | 0.002428 |
| compose_select.test | RUN | 0.703376 | 3.485675 | 3.287559 | 0.001796 | 0.001783 | 0.002310 |
| composed.test | RUN | 0.701190 | 3.513941 | 3.219952 | 0.002056 | 0.002092 | 0.001884 |
| composed_select.test | RUN | 0.669369 | 3.463614 | 3.200841 | 0.002007 | 0.001942 | 0.001885 |
| config.test | RUN | 0.366292 | 2.225051 | 1.297676 | 0.001824 | 0.001937 | 0.001817 |
| config_select.test | RUN | 0.397622 | 2.356506 | 1.449681 | 0.001784 | 0.001804 | 0.002052 |
| connect.test | LINK | 1.279346 | 7.631692 | 6.981459 | — | — | — |
| connect_select.test | LINK | 1.286557 | 7.628553 | 7.029016 | — | — | — |
| connect_pipe.test | RUN | 0.640518 | 2.870866 | 2.501160 | 0.001788 | 0.001932 | 0.001992 |
| connect_pipe_select.test | RUN | 0.659832 | 3.012377 | 2.630282 | 0.001698 | 0.002016 | 0.001971 |
| consign.test | RUN | 0.516386 | 2.805710 | 2.395381 | 0.001706 | 0.001789 | 0.002027 |
| consign_select.test | RUN | 0.522380 | 2.858111 | 2.343559 | 0.001486 | 0.001660 | 0.001904 |
| coroutine.test | LINK | 0.124363 | 0.285483 | 0.338071 | — | — | — |
| coroutine_select.test | LINK | 0.127937 | 0.280021 | 0.326291 | — | — | — |
| deadline_timer.test | RUN | 0.743285 | 3.649907 | 3.261758 | 0.003258 | 0.003621 | 0.003466 |
| deadline_timer_select.test | RUN | 0.749225 | 3.648555 | 3.216335 | 0.003356 | 0.003154 | 0.003380 |
| deferred.test | RUN | 0.127263 | 0.252488 | 0.316150 | 0.001694 | 0.001953 | 0.001753 |
| deferred_select.test | RUN | 0.129568 | 0.253046 | 0.315980 | 0.001561 | 0.001760 | 0.001614 |
| detached.test | LINK | 0.148674 | 0.281499 | 0.341773 | — | — | — |
| detached_select.test | LINK | 0.153840 | 0.277665 | 0.336707 | — | — | — |
| disposition.test | RUN | 0.159052 | 0.675032 | 0.622168 | 0.001367 | 0.001858 | 0.001578 |
| disposition_select.test | RUN | 0.138674 | 0.669475 | 0.614749 | 0.001258 | 0.001908 | 0.001617 |
| error.test | RUN | 0.130041 | 0.656881 | 0.568062 | 0.001382 | 0.001908 | 0.001694 |
| error_select.test | RUN | 0.127292 | 0.648447 | 0.572171 | 0.001392 | 0.001835 | 0.001539 |
| file_base.test | LINK | 0.163153 | 0.534670 | 0.555306 | — | — | — |
| file_base_select.test | LINK | 0.163241 | 0.538439 | 0.551324 | — | — | — |
| fwd_first.test | LINK | 0.370149 | 0.888145 | 1.130087 | — | — | — |
| fwd_last.test | LINK | 0.366225 | 0.796476 | 1.099908 | — | — | — |
| generic_basic_endpoint.test | LINK | 0.144670 | 0.311888 | 0.408612 | — | — | — |
| generic_basic_endpoint_select.test | LINK | 0.143886 | 0.313357 | 0.401557 | — | — | — |
| generic_datagram_protocol.test | LINK | 0.581640 | 3.011021 | 2.334818 | — | — | — |
| generic_datagram_protocol_select.test | LINK | 0.569961 | 3.079912 | 2.320907 | — | — | — |
| generic_raw_protocol.test | LINK | 0.587827 | 2.912732 | 2.336345 | — | — | — |
| generic_raw_protocol_select.test | LINK | 0.574952 | 3.027520 | 2.272954 | — | — | — |
| generic_seq_packet_protocol.test | LINK | 0.505079 | 2.540100 | 2.035962 | — | — | — |
| generic_seq_packet_protocol_select.test | LINK | 0.502528 | 2.549368 | 2.024810 | — | — | — |
| generic_stream_protocol.test | LINK | 0.529904 | 2.655304 | 2.127467 | — | — | — |
| generic_stream_protocol_select.test | LINK | 0.525810 | 2.651068 | 2.158574 | — | — | — |
| high_resolution_timer.test | LINK | 0.244092 | 0.498521 | 0.631588 | — | — | — |
| high_resolution_timer_select.test | LINK | 0.244317 | 0.508432 | 0.674794 | — | — | — |
| immediate.test | LINK | 0.167973 | 0.383083 | 0.407373 | — | — | — |
| immediate_select.test | LINK | 0.167998 | 0.379367 | 0.405605 | — | — | — |
| inline_executor.test | RUN | 0.202703 | 0.574363 | 0.575270 | 0.001386 | 0.001434 | 0.001397 |
| inline_executor_select.test | RUN | 0.202692 | 0.599789 | 0.592643 | 0.001374 | 0.001455 | 0.001324 |
| inline_or_executor.test | RUN | 0.331894 | 1.678488 | 1.118935 | 0.001451 | 0.001480 | 0.001464 |
| inline_or_executor_select.test | RUN | 0.343541 | 1.742155 | 1.241340 | 0.001328 | 0.001512 | 0.001340 |
| io_context.test | RUN | 0.476512 | 2.609405 | 1.978863 | 0.002419 | 0.002372 | 0.002217 |
| io_context_select.test | RUN | 0.478701 | 2.597913 | 1.963801 | 0.002033 | 0.002081 | 0.002147 |
| io_context_strand.test | RUN | 0.422868 | 2.048487 | 1.703569 | 0.002101 | 0.002291 | 0.002151 |
| io_context_strand_select.test | RUN | 0.426939 | 2.040756 | 1.711597 | 0.001680 | 0.001911 | 0.002181 |
| ip_address.test | LINK | 0.158096 | 0.479481 | 0.670571 | — | — | — |
| ip_address_select.test | LINK | 0.155284 | 0.476452 | 0.637813 | — | — | — |
| ip_address_v4.test | LINK | 0.158202 | 0.502128 | 0.807423 | — | — | — |
| ip_address_v4_select.test | LINK | 0.158326 | 0.512885 | 0.796430 | — | — | — |
| ip_address_v6.test | LINK | 0.195953 | 0.654146 | 0.994621 | — | — | — |
| ip_address_v6_select.test | LINK | 0.195479 | 0.667218 | 0.989455 | — | — | — |
| ip_basic_endpoint.test | LINK | 0.148474 | 0.317175 | 0.620088 | — | — | — |
| ip_basic_endpoint_select.test | LINK | 0.148406 | 0.324983 | 0.632383 | — | — | — |
| ip_basic_resolver.test | LINK | 0.230515 | 0.473205 | 0.970402 | — | — | — |
| ip_basic_resolver_select.test | LINK | 0.234063 | 0.547132 | 1.002228 | — | — | — |
| ip_basic_resolver_entry.test | LINK | 0.082042 | 0.216445 | 0.263282 | — | — | — |
| ip_basic_resolver_entry_select.test | LINK | 0.082298 | 0.209079 | 0.275442 | — | — | — |
| ip_basic_resolver_iterator.test | LINK | 0.141863 | 0.429230 | 0.627078 | — | — | — |
| ip_basic_resolver_iterator_select.test | LINK | 0.142386 | 0.434967 | 0.634630 | — | — | — |
| ip_basic_resolver_query.test | LINK | 0.133576 | 0.445140 | 0.598393 | — | — | — |
| ip_basic_resolver_query_select.test | LINK | 0.133579 | 0.444134 | 0.600687 | — | — | — |
| ip_host_name.test | RUN | 0.142535 | 0.604824 | 0.683791 | 0.001261 | 0.001610 | 0.001773 |
| ip_host_name_select.test | RUN | 0.142613 | 0.608731 | 0.680731 | 0.001320 | 0.001368 | 0.001679 |
| ip_icmp.test | RUN | 0.649977 | 5.759099 | 4.855788 | 0.001262 | 0.001992 | 0.001706 |
| ip_icmp_select.test | RUN | 0.639646 | 5.823585 | 4.735449 | 0.001343 | 0.001860 | 0.001731 |
| ip_multicast.test | RUN | 0.411652 | 2.814945 | 2.645671 | 0.001458 | 0.001570 | 0.001951 |
| ip_multicast_select.test | RUN | 0.415676 | 2.804552 | 2.615227 | 0.001382 | 0.001708 | 0.001770 |
| ip_resolver_query_base.test | LINK | 0.103376 | 0.248743 | 0.279941 | — | — | — |
| ip_resolver_query_base_select.test | LINK | 0.099288 | 0.247718 | 0.305200 | — | — | — |
| ip_tcp.test | RUN | 0.980309 | 8.570264 | 7.376803 | 0.002064 | 0.002806 | 0.002274 |
| ip_tcp_select.test | RUN | 0.985678 | 8.909760 | 7.113607 | 0.001839 | 0.002642 | 0.002390 |
| ip_udp.test | RUN | 0.706097 | 6.146693 | 4.996796 | 0.001642 | 0.001952 | 0.001682 |
| ip_udp_select.test | RUN | 0.708408 | 6.304862 | 4.839141 | 0.001404 | 0.002166 | 0.001637 |
| ip_unicast.test | RUN | 0.372208 | 2.684822 | 2.169494 | 0.001419 | 0.001928 | 0.001521 |
| ip_unicast_select.test | RUN | 0.379588 | 2.685688 | 2.120827 | 0.001274 | 0.001878 | 0.001832 |
| ip_v6_only.test | RUN | 0.384989 | 2.816058 | 2.248501 | 0.001640 | 0.001954 | 0.001621 |
| ip_v6_only_select.test | RUN | 0.409830 | 2.875900 | 2.211347 | 0.001396 | 0.001712 | 0.001468 |
| is_read_buffered.test | RUN | 0.274859 | 0.826171 | 1.123407 | 0.001436 | 0.001743 | 0.001628 |
| is_read_buffered_select.test | RUN | 0.276710 | 0.863056 | 1.155611 | 0.001231 | 0.001728 | 0.001328 |
| is_write_buffered.test | RUN | 0.262007 | 0.826064 | 1.107538 | 0.001362 | 0.001657 | 0.001545 |
| is_write_buffered_select.test | RUN | 0.263710 | 0.833041 | 1.111892 | 0.001160 | 0.001761 | 0.001320 |
| local_basic_endpoint.test | LINK | 0.133561 | 0.465315 | 0.568355 | — | — | — |
| local_basic_endpoint_select.test | LINK | 0.133397 | 0.465401 | 0.580065 | — | — | — |
| local_connect_pair.test | LINK | 0.340527 | 2.620935 | 2.043985 | — | — | — |
| local_connect_pair_select.test | LINK | 0.339527 | 2.601337 | 2.011590 | — | — | — |
| local_datagram_protocol.test | LINK | 0.470631 | 3.475931 | 3.024888 | — | — | — |
| local_datagram_protocol_select.test | LINK | 0.481752 | 3.521801 | 2.950045 | — | — | — |
| local_seq_packet_protocol.test | LINK | 0.464954 | 3.310197 | 2.943184 | — | — | — |
| local_seq_packet_protocol_select.test | LINK | 0.461748 | 3.362681 | 2.933771 | — | — | — |
| local_stream_protocol.test | LINK | 0.438030 | 3.186204 | 2.745084 | — | — | — |
| local_stream_protocol_select.test | LINK | 0.441990 | 3.210281 | 2.706636 | — | — | — |
| placeholders.test | LINK | 0.087690 | 0.245977 | 0.298032 | — | — | — |
| placeholders_select.test | LINK | 0.088182 | 0.243891 | 0.296013 | — | — | — |
| posix_basic_descriptor.test | LINK | 0.240485 | 0.680466 | 0.854659 | — | — | — |
| posix_basic_descriptor_select.test | LINK | 0.253190 | 0.738819 | 1.040844 | — | — | — |
| posix_basic_stream_descriptor.test | LINK | 0.276977 | 0.679395 | 0.846983 | — | — | — |
| posix_basic_stream_descriptor_select.test | LINK | 0.289974 | 0.693838 | 1.055621 | — | — | — |
| posix_descriptor_base.test | LINK | 0.151111 | 0.260826 | 0.298285 | — | — | — |
| posix_descriptor_base_select.test | LINK | 0.144922 | 0.259455 | 0.296806 | — | — | — |
| posix_stream_descriptor.test | LINK | 0.670373 | 3.260776 | 2.767868 | — | — | — |
| posix_stream_descriptor_select.test | LINK | 0.661339 | 3.309470 | 2.845074 | — | — | — |
| prepend.test | RUN | 0.517378 | 2.643900 | 2.169698 | 0.001639 | 0.001723 | 0.001711 |
| prepend_select.test | RUN | 0.536428 | 2.719753 | 2.153535 | 0.001849 | 0.001735 | 0.001429 |
| random_access_file.test | LINK | 0.303905 | 0.601965 | 0.723576 | — | — | — |
| random_access_file_select.test | LINK | 0.323557 | 0.643531 | 0.898950 | — | — | — |
| read.test | RUN | 2.264609 | 17.615922 | 12.831215 | 0.002430 | 0.002202 | 0.002090 |
| read_select.test | RUN | 2.280380 | 17.666892 | 12.821794 | 0.002208 | 0.002209 | 0.002226 |
| read_at.test | RUN | 2.206371 | 26.580182 | 17.905889 | 0.002658 | 0.002961 | 0.002414 |
| read_at_select.test | RUN | 2.207979 | 26.703577 | 17.805929 | 0.002624 | 0.002533 | 0.002505 |
| read_until.test | RUN | 1.005209 | 6.392938 | 4.508817 | 0.001952 | 0.002082 | 0.001863 |
| read_until_select.test | RUN | 1.010137 | 6.377220 | 4.618805 | 0.001955 | 0.002036 | 0.001838 |
| readable_pipe.test | LINK | 0.529204 | 2.706114 | 2.106314 | — | — | — |
| readable_pipe_select.test | LINK | 0.540059 | 2.883958 | 2.244187 | — | — | — |
| recycling_allocator.test | RUN | 0.169699 | 0.421443 | 0.425700 | 0.001166 | 0.001772 | 0.001626 |
| recycling_allocator_select.test | RUN | 0.168486 | 0.411494 | 0.424556 | 0.001923 | 0.001764 | 0.001639 |
| redirect_disposition.test | LINK | 0.662343 | 3.838437 | 3.258619 | — | — | — |
| redirect_disposition_select.test | LINK | 0.655392 | 3.814485 | 3.236224 | — | — | — |
| redirect_error.test | LINK | 0.599524 | 3.132719 | 2.834308 | — | — | — |
| redirect_error_select.test | LINK | 0.603698 | 3.128297 | 2.796441 | — | — | — |
| registered_buffer.test | LINK | 0.153686 | 0.316837 | 0.383597 | — | — | — |
| registered_buffer_select.test | LINK | 0.152163 | 0.320763 | 0.387595 | — | — | — |
| signal_set.test | RUN | 0.490570 | 2.562062 | 1.940985 | 0.001360 | 0.001690 | 0.001708 |
| signal_set_select.test | RUN | 0.495631 | 2.659654 | 2.144781 | 0.001632 | 0.001698 | 0.001752 |
| signal_set_base.test | LINK | 0.134951 | 0.249807 | 0.259618 | — | — | — |
| signal_set_base_select.test | LINK | 0.133164 | 0.252166 | 0.256279 | — | — | — |
| socket_base.test | RUN | 0.605096 | 4.062421 | 2.979688 | 0.001955 | 0.001997 | 0.001442 |
| socket_base_select.test | RUN | 0.610684 | 3.906953 | 2.952998 | 0.001540 | 0.001901 | 0.001624 |
| spawn.test | RUN | 1.062858 | 6.210146 | 5.278103 | 0.001813 | 0.002142 | 0.001861 |
| spawn_select.test | RUN | 1.063849 | 6.218011 | 5.244760 | 0.001941 | 0.002071 | 0.001964 |
| static_thread_pool.test | RUN | 0.268500 | 0.622100 | 0.654411 | 0.001623 | 0.001489 | 0.001624 |
| static_thread_pool_select.test | RUN | 0.281474 | 0.638937 | 0.819054 | 0.001372 | 0.001426 | 0.001611 |
| steady_timer.test | LINK | 0.295578 | 0.673191 | 0.948139 | — | — | — |
| steady_timer_select.test | LINK | 0.302512 | 0.702717 | 0.977172 | — | — | — |
| strand.test | RUN | 0.638691 | 3.552709 | 3.095594 | 0.002173 | 0.002460 | 0.002360 |
| strand_select.test | RUN | 0.654284 | 3.512771 | 3.102954 | 0.002461 | 0.002259 | 0.002398 |
| stream_file.test | LINK | 0.278047 | 0.664425 | 0.725366 | — | — | — |
| stream_file_select.test | LINK | 0.290890 | 0.698333 | 0.859652 | — | — | — |
| streambuf.test | RUN | 0.154875 | 0.438951 | 0.484318 | 0.001266 | 0.001449 | 0.001250 |
| streambuf_select.test | RUN | 0.139588 | 0.367371 | 0.425310 | 0.001265 | 0.001441 | 0.001168 |
| system_timer.test | LINK | 0.441472 | 2.401326 | 1.796632 | — | — | — |
| system_timer_select.test | LINK | 0.448961 | 2.364353 | 1.761433 | — | — | — |
| system_context.test | LINK | 0.207305 | 0.406435 | 0.428048 | — | — | — |
| system_context_select.test | LINK | 0.213603 | 0.447037 | 0.528487 | — | — | — |
| system_executor.test | LINK | 0.272853 | 1.373834 | 0.845829 | — | — | — |
| system_executor_select.test | LINK | 0.278373 | 1.375285 | 0.924430 | — | — | — |
| this_coro.test | LINK | 0.083556 | 0.160883 | 0.176775 | — | — | — |
| this_coro_select.test | LINK | 0.079844 | 0.160394 | 0.166417 | — | — | — |
| thread_pool.test | RUN | 0.302547 | 1.731995 | 1.091137 | 0.002269 | 0.002488 | 0.002340 |
| thread_pool_select.test | RUN | 0.315216 | 1.743236 | 1.168652 | 0.002212 | 0.002425 | 0.002353 |
| time_traits.test | LINK | 0.162511 | 0.312153 | 0.343806 | — | — | — |
| time_traits_select.test | LINK | 0.168611 | 0.315469 | 0.341935 | — | — | — |
| ts_buffer.test | LINK | 0.166970 | 0.366566 | 0.365507 | — | — | — |
| ts_buffer_select.test | LINK | 0.172308 | 0.462785 | 0.365144 | — | — | — |
| ts_executor.test | LINK | 0.240238 | 0.756558 | 0.587362 | — | — | — |
| ts_executor_select.test | LINK | 0.241008 | 0.804531 | 0.702204 | — | — | — |
| ts_internet.test | LINK | 0.244272 | 0.827844 | 0.689627 | — | — | — |
| ts_internet_select.test | LINK | 0.241946 | 0.866122 | 0.711875 | — | — | — |
| ts_io_context.test | LINK | 0.200746 | 0.629410 | 0.491278 | — | — | — |
| ts_io_context_select.test | LINK | 0.200502 | 0.672707 | 0.846453 | — | — | — |
| ts_net.test | LINK | 0.288570 | 0.988022 | 1.376671 | — | — | — |
| ts_net_select.test | LINK | 0.294453 | 1.020514 | 1.408274 | — | — | — |
| ts_netfwd.test | LINK | 0.294975 | 0.970943 | 1.398817 | — | — | — |
| ts_netfwd_select.test | LINK | 0.299585 | 1.007216 | 1.434377 | — | — | — |
| ts_socket.test | LINK | 0.244923 | 0.757502 | 1.056864 | — | — | — |
| ts_socket_select.test | LINK | 0.248267 | 0.800354 | 1.088314 | — | — | — |
| ts_timer.test | LINK | 0.220490 | 0.686245 | 0.927158 | — | — | — |
| ts_timer_select.test | LINK | 0.226054 | 0.719908 | 0.944577 | — | — | — |
| use_awaitable.test | LINK | 0.088712 | 0.236027 | 0.269214 | — | — | — |
| use_awaitable_select.test | LINK | 0.088213 | 0.228698 | 0.271021 | — | — | — |
| wait_traits.test | LINK | 0.080685 | 0.234172 | 0.272415 | — | — | — |
| wait_traits_select.test | LINK | 0.078073 | 0.228659 | 0.266339 | — | — | — |
| windows_basic_object_handle.test | LINK | 0.080744 | 0.240569 | 0.262480 | — | — | — |
| windows_basic_object_handle_select.test | LINK | 0.079240 | 0.241027 | 0.267299 | — | — | — |
| windows_basic_overlapped_handle.test | LINK | 0.077309 | 0.240550 | 0.257159 | — | — | — |
| windows_basic_overlapped_handle_select.test | LINK | 0.079822 | 0.250879 | 0.260513 | — | — | — |
| windows_basic_random_access_handle.test | LINK | 0.082682 | 0.229828 | 0.250769 | — | — | — |
| windows_basic_random_access_handle_select.test | LINK | 0.080027 | 0.229866 | 0.252416 | — | — | — |
| windows_basic_stream_handle.test | LINK | 0.080569 | 0.233249 | 0.264287 | — | — | — |
| windows_basic_stream_handle_select.test | LINK | 0.079195 | 0.237520 | 0.257993 | — | — | — |
| windows_object_handle.test | LINK | 0.209549 | 0.653449 | 0.684832 | — | — | — |
| windows_object_handle_select.test | LINK | 0.218053 | 0.679815 | 0.863287 | — | — | — |
| windows_overlapped_ptr.test | LINK | 0.220474 | 0.692004 | 0.749220 | — | — | — |
| windows_overlapped_ptr_select.test | LINK | 0.225036 | 0.745083 | 0.922458 | — | — | — |
| windows_random_access_handle.test | LINK | 0.210821 | 0.655398 | 0.685006 | — | — | — |
| windows_random_access_handle_select.test | LINK | 0.217043 | 0.683287 | 0.850600 | — | — | — |
| windows_stream_handle.test | LINK | 0.202444 | 0.651599 | 0.691756 | — | — | — |
| windows_stream_handle_select.test | LINK | 0.210226 | 0.697664 | 0.854448 | — | — | — |
| writable_pipe.test | LINK | 0.463904 | 2.685456 | 2.240691 | — | — | — |
| writable_pipe_select.test | LINK | 0.518350 | 2.759711 | 2.311878 | — | — | — |
| write.test | RUN | 2.094012 | 14.416499 | 12.139112 | 0.002362 | 0.002310 | 0.002146 |
| write_select.test | RUN | 2.132255 | 14.264168 | 12.295590 | 0.002304 | 0.002376 | 0.002070 |
| write_at.test | RUN | 2.083224 | 22.184270 | 15.934652 | 0.002470 | 0.002544 | 0.002394 |
| write_at_select.test | RUN | 2.145270 | 21.562720 | 16.120015 | 0.002461 | 0.002523 | 0.002431 |
| any_executor.test | RUN | 0.752533 | 7.131752 | 4.857910 | 0.002347 | 0.002504 | 0.002510 |
| blocking.test | RUN | 1.352312 | 8.181184 | 9.482777 | 0.006144 | 0.006048 | 0.006654 |
| blocking_adaptation.test | RUN | 0.694681 | 3.397257 | 4.414911 | 0.003034 | 0.003834 | 0.003043 |
| context_as.test | RUN | 0.424905 | 2.448726 | 1.570845 | 0.001478 | 0.002042 | 0.001747 |
| executor.test | RUN | 0.113645 | 0.236174 | 0.286499 | 0.001380 | 0.001676 | 0.001651 |
| inline_exception_handling.test | RUN | 1.211141 | 7.367124 | 9.283823 | 0.004438 | 0.004848 | 0.004373 |
| invocable_archetype.test | RUN | 0.105879 | 0.246160 | 0.253885 | 0.001296 | 0.001652 | 0.001616 |
| mapping.test | RUN | 1.342098 | 7.555725 | 9.334060 | 0.004398 | 0.004805 | 0.004496 |
| outstanding_work.test | RUN | 0.609616 | 3.300153 | 4.244516 | 0.003710 | 0.003780 | 0.003534 |
| prefer_only.test | RUN | 0.227215 | 1.468843 | 0.949335 | 0.001639 | 0.001793 | 0.001602 |
| relationship.test | RUN | 0.571573 | 2.825167 | 3.799560 | 0.002607 | 0.002788 | 0.002632 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.025× | 1.023×, 1.027× | 0.998× |
| clang | 0.995× | 0.982×, 1.008× | 0.992× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| any_completion_executor.test | 5 | 0.001466s | 0.001473s | 0.001417s | byte equality observed |
| any_completion_executor_select.test | 5 | 0.001424s | 0.001443s | 0.001401s | byte equality observed |
| any_completion_handler.test | 9 | 0.001142s | 0.001151s | 0.001088s | byte equality observed |
| any_completion_handler_select.test | 10 | 0.001154s | 0.001171s | 0.001096s | byte equality observed |
| any_io_executor.test | 6 | 0.001422s | 0.001450s | 0.001381s | byte equality observed |
| any_io_executor_select.test | 7 | 0.001448s | 0.001457s | 0.001394s | byte equality observed |
| append.test | 10 | 0.001116s | 0.001099s | 0.001045s | byte equality observed |
| append_select.test | 7 | 0.001075s | 0.001103s | 0.001023s | byte equality observed |
| as_tuple.test | 7 | 0.001162s | 0.001189s | 0.001115s | byte equality observed |
| as_tuple_select.test | 8 | 0.001104s | 0.001133s | 0.001040s | byte equality observed |
| bind_allocator.test | 1 | 0.001596s | 0.001579s | 0.001494s | byte equality observed |
| bind_allocator_select.test | 1 | 0.001278s | 0.001308s | 0.001274s | byte equality observed |
| bind_cancellation_slot.test | 10 | 0.001042s | 0.001089s | 0.000999s | byte equality observed |
| bind_cancellation_slot_select.test | 10 | 0.000918s | 0.000957s | 0.000875s | byte equality observed |
| bind_executor.test | 1 | 0.001592s | 0.001621s | 0.001522s | byte equality observed |
| bind_executor_select.test | 1 | 0.001955s | 0.001965s | 0.001909s | byte equality observed |
| bind_immediate_executor.test | 10 | 0.000951s | 0.000978s | 0.000923s | byte equality observed |
| bind_immediate_executor_select.test | 10 | 0.000908s | 0.000940s | 0.000906s | byte equality observed |
| buffer.test | 10 | 0.000907s | 0.000895s | 0.000868s | byte equality observed |
| buffer_select.test | 10 | 0.000890s | 0.000892s | 0.000850s | byte equality observed |
| buffered_read_stream.test | 10 | 0.001182s | 0.001198s | 0.001129s | byte equality observed |
| buffered_read_stream_select.test | 10 | 0.001151s | 0.001139s | 0.001101s | byte equality observed |
| buffered_stream.test | 10 | 0.001189s | 0.001186s | 0.001117s | byte equality observed |
| buffered_stream_select.test | 10 | 0.001143s | 0.001161s | 0.001134s | byte equality observed |
| buffered_write_stream.test | 10 | 0.001195s | 0.001169s | 0.001139s | byte equality observed |
| buffered_write_stream_select.test | 10 | 0.001109s | 0.001156s | 0.001121s | byte equality observed |
| buffers_iterator.test | 10 | 0.000896s | 0.000875s | 0.000851s | byte equality observed |
| buffers_iterator_select.test | 10 | 0.000857s | 0.000885s | 0.000815s | byte equality observed |
| cancel_after.test | 1 | 0.003338s | 0.003355s | 0.003314s | byte equality observed |
| cancel_after_select.test | 1 | 0.002755s | 0.002645s | 0.002831s | byte equality observed |
| cancel_at.test | 1 | 0.003703s | 0.003836s | 0.003818s | byte equality observed |
| cancel_at_select.test | 1 | 0.003712s | 0.003811s | 0.003710s | byte equality observed |
| co_composed.test | 10 | 0.000893s | 0.000888s | 0.000864s | byte equality observed |
| co_composed_select.test | 10 | 0.000841s | 0.000852s | 0.000822s | byte equality observed |
| compose.test | 1 | 0.001637s | 0.001534s | 0.001603s | byte equality observed |
| compose_select.test | 1 | 0.001317s | 0.001245s | 0.001296s | byte equality observed |
| composed.test | 1 | 0.001986s | 0.002007s | 0.001968s | byte equality observed |
| composed_select.test | 1 | 0.001535s | 0.001529s | 0.001461s | byte equality observed |
| config.test | 10 | 0.000958s | 0.001015s | 0.000923s | byte equality observed |
| config_select.test | 10 | 0.000946s | 0.000976s | 0.000913s | byte equality observed |
| connect_pipe.test | 10 | 0.000979s | 0.001009s | 0.000931s | byte equality observed |
| connect_pipe_select.test | 10 | 0.000953s | 0.000944s | 0.000952s | byte equality observed |
| consign.test | 10 | 0.000929s | 0.000959s | 0.000930s | byte equality observed |
| consign_select.test | 10 | 0.000922s | 0.000915s | 0.000879s | byte equality observed |
| deadline_timer.test | 1 | 0.002247s | 0.002246s | 0.002338s | byte equality observed |
| deadline_timer_select.test | 1 | 0.002040s | 0.002138s | 0.002092s | byte equality observed |
| deferred.test | 8 | 0.000888s | 0.000937s | 0.000862s | byte equality observed |
| deferred_select.test | 10 | 0.000824s | 0.000841s | 0.000800s | byte equality observed |
| disposition.test | 10 | 0.000861s | 0.000885s | 0.000862s | byte equality observed |
| disposition_select.test | 10 | 0.000859s | 0.000902s | 0.000861s | byte equality observed |
| error.test | 10 | 0.000853s | 0.000888s | 0.000829s | byte equality observed |
| error_select.test | 10 | 0.000842s | 0.000884s | 0.000828s | byte equality observed |
| inline_executor.test | 10 | 0.000848s | 0.000891s | 0.000837s | byte equality observed |
| inline_executor_select.test | 10 | 0.000852s | 0.000882s | 0.000841s | byte equality observed |
| inline_or_executor.test | 10 | 0.000868s | 0.000881s | 0.000844s | byte equality observed |
| inline_or_executor_select.test | 10 | 0.000856s | 0.000896s | 0.000847s | byte equality observed |
| io_context.test | 1 | 0.001795s | 0.001850s | 0.001803s | byte equality observed |
| io_context_select.test | 1 | 0.002110s | 0.002305s | 0.002134s | byte equality observed |
| io_context_strand.test | 1 | 0.002193s | 0.002222s | 0.002136s | byte equality observed |
| io_context_strand_select.test | 1 | 0.001870s | 0.001908s | 0.001851s | byte equality observed |
| ip_host_name.test | 10 | 0.000881s | 0.000927s | 0.000856s | byte equality observed |
| ip_host_name_select.test | 10 | 0.000825s | 0.000869s | 0.000821s | byte equality observed |
| ip_icmp.test | 10 | 0.000862s | 0.000892s | 0.000834s | byte equality observed |
| ip_icmp_select.test | 10 | 0.000866s | 0.000891s | 0.000849s | byte equality observed |
| ip_multicast.test | 10 | 0.000929s | 0.000971s | 0.000935s | byte equality observed |
| ip_multicast_select.test | 10 | 0.000908s | 0.000961s | 0.000908s | byte equality observed |
| ip_tcp.test | 10 | 0.001282s | 0.001332s | 0.001290s | byte equality observed |
| ip_tcp_select.test | 10 | 0.001218s | 0.001295s | 0.001224s | byte equality observed |
| ip_udp.test | 10 | 0.000942s | 0.000997s | 0.000949s | byte equality observed |
| ip_udp_select.test | 10 | 0.000932s | 0.000964s | 0.000922s | byte equality observed |
| ip_unicast.test | 10 | 0.000906s | 0.000937s | 0.000890s | byte equality observed |
| ip_unicast_select.test | 10 | 0.000886s | 0.000929s | 0.000875s | byte equality observed |
| ip_v6_only.test | 10 | 0.000892s | 0.000941s | 0.000891s | byte equality observed |
| ip_v6_only_select.test | 10 | 0.000881s | 0.000925s | 0.000871s | byte equality observed |
| is_read_buffered.test | 10 | 0.000823s | 0.000862s | 0.000810s | byte equality observed |
| is_read_buffered_select.test | 10 | 0.000814s | 0.000892s | 0.000814s | byte equality observed |
| is_write_buffered.test | 10 | 0.000819s | 0.000894s | 0.000818s | byte equality observed |
| is_write_buffered_select.test | 10 | 0.000841s | 0.000894s | 0.000817s | byte equality observed |
| prepend.test | 10 | 0.000926s | 0.000973s | 0.000879s | byte equality observed |
| prepend_select.test | 10 | 0.000909s | 0.000967s | 0.000855s | byte equality observed |
| read.test | 10 | 0.001264s | 0.001320s | 0.001222s | byte equality observed |
| read_at.test | 10 | 0.001433s | 0.001604s | 0.001387s | byte equality observed |
| read_at_select.test | 10 | 0.001425s | 0.001585s | 0.001388s | byte equality observed |
| read_select.test | 10 | 0.001248s | 0.001330s | 0.001273s | byte equality observed |
| read_until.test | 10 | 0.001059s | 0.001088s | 0.001077s | byte equality observed |
| read_until_select.test | 10 | 0.001026s | 0.001099s | 0.001019s | byte equality observed |
| recycling_allocator.test | 10 | 0.000869s | 0.000915s | 0.000907s | byte equality observed |
| recycling_allocator_select.test | 10 | 0.000878s | 0.000922s | 0.000882s | byte equality observed |
| signal_set.test | 10 | 0.000879s | 0.000982s | 0.000916s | byte equality observed |
| signal_set_select.test | 10 | 0.000888s | 0.000966s | 0.000890s | byte equality observed |
| socket_base.test | 10 | 0.000992s | 0.001072s | 0.001000s | byte equality observed |
| socket_base_select.test | 10 | 0.000956s | 0.001052s | 0.000972s | byte equality observed |
| spawn.test | 10 | 0.001059s | 0.001099s | 0.001077s | byte equality observed |
| spawn_select.test | 10 | 0.001043s | 0.001121s | 0.001068s | byte equality observed |
| static_thread_pool.test | 10 | 0.000882s | 0.000929s | 0.000863s | byte equality observed |
| static_thread_pool_select.test | 10 | 0.000848s | 0.000886s | 0.000873s | byte equality observed |
| strand.test | 1 | 0.001801s | 0.001904s | 0.001806s | byte equality observed |
| strand_select.test | 1 | 0.001384s | 0.001492s | 0.001489s | byte equality observed |
| streambuf.test | 10 | 0.000922s | 0.001007s | 0.000910s | byte equality observed |
| streambuf_select.test | 10 | 0.000887s | 0.000953s | 0.000892s | byte equality observed |
| thread_pool.test | 10 | 0.001878s | 0.001936s | 0.001884s | byte equality observed |
| thread_pool_select.test | 10 | 0.001857s | 0.001937s | 0.001858s | byte equality observed |
| write.test | 10 | 0.001295s | 0.001362s | 0.001295s | byte equality observed |
| write_at.test | 10 | 0.001396s | 0.001472s | 0.001368s | byte equality observed |
| write_at_select.test | 10 | 0.001386s | 0.001453s | 0.001370s | byte equality observed |
| write_select.test | 10 | 0.001320s | 0.001329s | 0.001278s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52977589836).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
